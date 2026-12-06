import * as cp from 'child_process';
import { randomUUID } from 'crypto';
import { isAbsolute } from 'path';
import { TextDecoder } from 'util';

const PROTOCOL_VERSION = '2.0';
const POLICY_CONTRACT_VERSION = '1.0';
const MAX_FRAME_BYTES = 12 * 1024 * 1024;
const MAX_STDERR_BYTES = 16 * 1024;
const MAX_STARTS = 3;
const MAX_REQUESTS_PER_PROCESS = 4096;
const MAX_CAPTURE_BYTES = 10 * 1024 * 1024;

type JsonObject = Record<string, unknown>;
type SpawnSidecar = (executable: string) => cp.ChildProcessWithoutNullStreams;

export interface SidecarClientOptions {
  /** Resolve only the extension-packaged executable; never accept a workspace/provider path. */
  resolveExecutable: () => string;
  extensionVersion: string;
  handshakeTimeoutMs?: number;
  requestTimeoutMs?: number;
  shutdownTimeoutMs?: number;
  spawnProcess?: SpawnSidecar;
  sleep?: (milliseconds: number) => Promise<void>;
}

export interface SidecarDecision {
  contractVersion: '1.0';
  proposalId: string;
  decision: 'deny' | 'approval_required' | 'allow';
  reasonCode: string;
  message: string;
}

export interface WorkspaceCaptureAcknowledgement {
  captured: true;
  byteLength: number;
}

/**
 * Parent-owned protocol v2 transport. A returned "allow" is a policy result
 * only; it is never an execution capability or workspace-write grant.
 *
 * Workspace captures are acknowledged only. File bytes and trusted snapshot
 * metadata remain inside Rust and are not exposed through this client.
 */
export class RustSidecarClient implements vscodeDisposable {
  private child?: cp.ChildProcessWithoutNullStreams;
  private stdoutBuffer = Buffer.alloc(0);
  private stderrTail = Buffer.alloc(0);
  private pending?: { requestId: string; resolve: (message: JsonObject) => void; reject: (error: Error) => void };
  private busy = false;
  private started = false;
  private closed = false;
  private starts = 0;
  private requestsSent = 0;
  private seenRequestIds = new Set<string>();
  private serverCapabilities = new Set<string>();
  private stderrTextDecoder = new TextDecoder();

  constructor(private readonly options: SidecarClientOptions) {}

  /** Runtime capabilities report implemented protocol features, never authorization grants. */
  hasCapability(name: string): boolean {
    return this.serverCapabilities.has(name);
  }

  async evaluate(proposal: JsonObject, signal?: AbortSignal): Promise<SidecarDecision> {
    // Snapshot and validate the complete JSON wire payload synchronously, before
    // request()/startup can yield control to the caller or sidecar lifecycle.
    const proposalSnapshot = snapshotJsonObject(proposal);
    if (typeof proposalSnapshot.proposalId !== 'string' || !isValidProposalId(proposalSnapshot.proposalId)) {
      throw new Error('Proposal identifier is invalid.');
    }
    const expectedProposalId = proposalSnapshot.proposalId;
    const response = await this.request({
      messageType: 'evaluate',
      proposal: proposalSnapshot
    }, signal);
    if (response.messageType === 'error') throw protocolError(response);
    if (response.messageType !== 'decision' || !isObject(response.decision) ||
        !hasExactKeys(response, ['protocolVersion', 'messageType', 'requestId', 'decision'])) {
      await this.terminate();
      throw new Error('Unexpected sidecar decision response.');
    }
    const decision = response.decision;
    if (decision.contractVersion !== POLICY_CONTRACT_VERSION ||
        typeof decision.proposalId !== 'string' || decision.proposalId !== expectedProposalId ||
        !['deny', 'approval_required', 'allow'].includes(String(decision.decision)) ||
        typeof decision.reasonCode !== 'string' || !/^[A-Z0-9_]{1,64}$/.test(decision.reasonCode) ||
        typeof decision.message !== 'string' || decision.message.length > 2000) {
      await this.terminate();
      throw new Error('Invalid sidecar decision payload.');
    }
    return decision as unknown as SidecarDecision;
  }

  async registerWorkspace(selectedRoot: string, displayName?: string, signal?: AbortSignal): Promise<string> {
    if (typeof selectedRoot !== 'string' || !isAbsolute(selectedRoot) ||
        Buffer.byteLength(selectedRoot, 'utf8') > 4096 || selectedRoot.includes('\0')) {
      throw new Error('Workspace selection must be a bounded absolute path.');
    }
    if (displayName !== undefined && (displayName.trim().length === 0 ||
        Buffer.byteLength(displayName, 'utf8') > 128 || displayName.includes('\0'))) {
      throw new Error('Workspace display name is invalid.');
    }
    const response = await this.request({
      messageType: 'registerWorkspace',
      selectedRoot,
      ...(displayName === undefined ? {} : { displayName })
    }, signal);
    if (response.messageType === 'error') throw protocolError(response);
    if (response.messageType !== 'workspaceRegistered' ||
        !hasExactKeys(response, ['protocolVersion', 'messageType', 'requestId', 'workspaceHandle']) ||
        typeof response.workspaceHandle !== 'string' || !/^[a-f0-9]{64}$/.test(response.workspaceHandle)) {
      await this.terminate();
      throw new Error('Invalid workspace registration response.');
    }
    return response.workspaceHandle;
  }

  async captureWorkspaceFile(
    workspaceHandle: string,
    relativePath: string,
    maxBytes: number,
    signal?: AbortSignal
  ): Promise<WorkspaceCaptureAcknowledgement> {
    if (!isWorkspaceHandle(workspaceHandle)) throw new Error('Workspace handle is invalid.');
    if (!isSafePortableRelativePath(relativePath)) throw new Error('Workspace relative path is invalid.');
    if (!Number.isSafeInteger(maxBytes) || maxBytes < 1 || maxBytes > MAX_CAPTURE_BYTES) {
      throw new Error('Workspace capture byte limit is invalid.');
    }
    const response = await this.request({
      messageType: 'captureWorkspaceFile',
      workspaceHandle,
      relativePath,
      maxBytes
    }, signal);
    if (response.messageType === 'error') throw protocolError(response);
    if (response.messageType !== 'workspaceFileCaptured' ||
        !hasExactKeys(response, ['protocolVersion', 'messageType', 'requestId', 'captured', 'byteLength']) ||
        response.captured !== true || !Number.isSafeInteger(response.byteLength) ||
        (response.byteLength as number) < 0 || (response.byteLength as number) > maxBytes) {
      await this.terminate();
      throw new Error('Invalid workspace capture acknowledgement.');
    }
    return { captured: true, byteLength: response.byteLength as number };
  }

  async revokeWorkspace(workspaceHandle: string, signal?: AbortSignal): Promise<void> {
    if (!isWorkspaceHandle(workspaceHandle)) throw new Error('Workspace handle is invalid.');
    const response = await this.request({ messageType: 'revokeWorkspace', workspaceHandle }, signal);
    if (response.messageType === 'error') throw protocolError(response);
    if (response.messageType !== 'workspaceRevoked' ||
        !hasExactKeys(response, ['protocolVersion', 'messageType', 'requestId', 'revoked']) ||
        response.revoked !== true) {
      await this.terminate();
      throw new Error('Invalid workspace revocation response.');
    }
  }

  async start(signal?: AbortSignal): Promise<void> {
    if (this.closed) throw new Error('Sidecar client has been disposed.');
    if (this.started && this.child) return;
    if (this.starts >= MAX_STARTS) throw new Error('Sidecar restart budget exhausted.');
    if (this.starts > 0) await (this.options.sleep ?? delay)(250 * (2 ** (this.starts - 1)));
    this.starts += 1;
    throwIfAborted(signal);
    const executable = this.options.resolveExecutable();
    if (!executable || executable.includes('\0')) throw new Error('Packaged sidecar executable is unavailable.');
    const spawnProcess = this.options.spawnProcess ?? ((path: string) =>
      cp.spawn(path, [], { shell: false, windowsHide: true, stdio: ['pipe', 'pipe', 'pipe'] }) as cp.ChildProcessWithoutNullStreams);
    const child = spawnProcess(executable);
    this.child = child;
    this.stdoutBuffer = Buffer.alloc(0);
    this.stderrTail = Buffer.alloc(0);
    this.requestsSent = 0;
    this.seenRequestIds.clear();
    child.stdout.on('data', (chunk: Buffer) => this.onStdout(Buffer.from(chunk)));
    child.stderr.on('data', (chunk: Buffer) => this.onStderr(Buffer.from(chunk)));
    child.on('error', error => this.fail(error));
    child.on('exit', (code, signal) => {
      this.started = false;
      this.fail(new Error(`Sidecar exited unexpectedly (code=${code ?? 'null'}, signal=${signal ?? 'null'}).`));
    });

    const requestId = randomUUID();
    let response: JsonObject;
    try {
      response = await this.exchange({
        protocolVersion: PROTOCOL_VERSION,
        messageType: 'hello',
        requestId,
        client: { name: 'loco-vscode-extension', version: this.options.extensionVersion }
      }, this.options.handshakeTimeoutMs ?? 5000, signal);
    } catch (error) {
      await this.terminate();
      throw error;
    }
    if (response.messageType !== 'hello' || !isObject(response.server) ||
        !hasExactKeys(response, ['protocolVersion', 'messageType', 'requestId', 'server']) ||
        !hasExactKeys(response.server, ['name', 'version', 'capabilities']) ||
        response.server.name !== 'loco-rust-authority' ||
        typeof response.server.version !== 'string' || response.server.version.length < 1 ||
        response.server.version.length > 64 ||
        !Array.isArray(response.server.capabilities) ||
        response.server.capabilities.some(capability =>
          typeof capability !== 'string' || !/^[a-z0-9_]{1,64}$/.test(capability)) ||
        !response.server.capabilities.includes('proposal_evaluation') ||
        !response.server.capabilities.includes('workspace_registration') ||
        !response.server.capabilities.includes('workspace_capture') ||
        !response.server.capabilities.includes('workspace_revocation')) {
      await this.terminate();
      throw new Error('Rust sidecar handshake did not satisfy the v2 contract.');
    }
    this.serverCapabilities = new Set(response.server.capabilities as string[]);
    this.started = true;
  }

  async shutdown(): Promise<void> {
    if (!this.child) return;
    if (this.started && !this.busy) {
      try {
        const response = await this.exchange({
          protocolVersion: PROTOCOL_VERSION,
          messageType: 'shutdown',
          requestId: randomUUID()
        }, this.options.shutdownTimeoutMs ?? 2000);
        if (response.messageType !== 'shutdown' || response.accepted !== true ||
            !hasExactKeys(response, ['protocolVersion', 'messageType', 'requestId', 'accepted'])) {
          throw new Error('Sidecar shutdown was not acknowledged.');
        }
      } catch {
        // Termination below is the bounded fail-closed fallback.
      }
    }
    await this.terminate();
  }

  dispose(): void {
    this.closed = true;
    void this.terminate();
  }

  private async request(fields: JsonObject, signal?: AbortSignal): Promise<JsonObject> {
    if (this.busy) throw new Error('A sidecar request is already in progress.');
    this.busy = true;
    try {
      throwIfAborted(signal);
      await this.ensureStarted(signal);
      const response = await this.exchange({
        protocolVersion: PROTOCOL_VERSION,
        ...fields,
        requestId: randomUUID()
      }, this.options.requestTimeoutMs ?? 30_000, signal);
      if (response.messageType === 'error') {
        if (!hasExactKeys(response, ['protocolVersion', 'messageType', 'requestId', 'error']) ||
            !isObject(response.error) ||
            !hasExactKeys(response.error, ['code', 'message', 'retryable']) ||
            typeof response.error.code !== 'string' || !/^[A-Z0-9_]{1,64}$/.test(response.error.code) ||
            typeof response.error.message !== 'string' || response.error.message.length > 512 ||
            typeof response.error.retryable !== 'boolean') {
          throw new Error('Invalid sidecar error response.');
        }
      }
      return response;
    } catch (error) {
      await this.terminate();
      throw error;
    } finally {
      this.busy = false;
    }
  }

  private async ensureStarted(signal?: AbortSignal): Promise<void> {
    if (!this.started) await this.start(signal);
  }

  private exchange(message: JsonObject, timeoutMs: number, signal?: AbortSignal): Promise<JsonObject> {
    const child = this.child;
    if (!child || child.killed) return Promise.reject(new Error('Sidecar process is unavailable.'));
    if (this.pending) return Promise.reject(new Error('Sidecar protocol permits one outstanding request.'));
    const requestId = String(message.requestId);
    if (!isValidId(requestId) || this.seenRequestIds.has(requestId)) {
      return Promise.reject(new Error('Sidecar request identifier is invalid or duplicated.'));
    }
    if (this.requestsSent >= MAX_REQUESTS_PER_PROCESS) {
      return Promise.reject(new Error('Sidecar process request budget is exhausted.'));
    }
    if (signal?.aborted) return Promise.reject(new Error('Sidecar request cancelled.'));
    this.seenRequestIds.add(requestId);
    this.requestsSent += 1;
    return new Promise<JsonObject>((resolve, reject) => {
      const cleanup = () => {
        clearTimeout(timer);
        signal?.removeEventListener('abort', onAbort);
      };
      const onAbort = () => {
        if (this.pending?.requestId !== requestId) return;
        this.pending = undefined;
        cleanup();
        reject(new Error('Sidecar request cancelled.'));
        void this.terminate();
      };
      const timer = setTimeout(() => {
        if (this.pending?.requestId !== requestId) return;
        this.pending = undefined;
        cleanup();
        reject(new Error('Sidecar request timed out.'));
        void this.terminate();
      }, timeoutMs);
      signal?.addEventListener('abort', onAbort, { once: true });
      this.pending = {
        requestId,
        resolve: value => { cleanup(); this.pending = undefined; resolve(value); },
        reject: error => { cleanup(); this.pending = undefined; reject(error); }
      };
      const frame = Buffer.from(JSON.stringify(message) + '\n', 'utf8');
      if (frame.length > MAX_FRAME_BYTES) {
        this.pending.reject(new Error('Sidecar request exceeds the frame limit.'));
        return;
      }
      child.stdin.write(frame, error => {
        if (error) this.fail(error);
      });
    });
  }

  private onStdout(chunk: Buffer): void {
    this.stdoutBuffer = Buffer.concat([this.stdoutBuffer, chunk]);
    if (this.stdoutBuffer.length > MAX_FRAME_BYTES && !this.stdoutBuffer.includes(0x0a)) {
      this.fail(new Error('Sidecar response exceeded the frame limit.'));
      return;
    }
    let newline: number;
    while ((newline = this.stdoutBuffer.indexOf(0x0a)) !== -1) {
      if (newline + 1 > MAX_FRAME_BYTES) { this.fail(new Error('Sidecar response exceeded the frame limit.')); return; }
      let frame = this.stdoutBuffer.subarray(0, newline);
      this.stdoutBuffer = this.stdoutBuffer.subarray(newline + 1);
      if (frame.length && frame[frame.length - 1] === 0x0d) frame = frame.subarray(0, -1);
      if (!frame.length) { this.fail(new Error('Sidecar emitted a blank protocol frame.')); return; }
      let parsed: unknown;
      try {
        const text = new TextDecoder('utf-8', { fatal: true }).decode(frame);
        parsed = parseJsonRejectingDuplicateKeys(text);
      } catch {
        this.fail(new Error('Sidecar emitted an invalid UTF-8 or JSON frame.'));
        return;
      }
      if (!isObject(parsed) || parsed.protocolVersion !== PROTOCOL_VERSION ||
          typeof parsed.requestId !== 'string' || !isValidId(parsed.requestId)) {
        this.fail(new Error('Sidecar emitted an invalid protocol envelope.'));
        return;
      }
      const pending = this.pending;
      if (!pending || parsed.requestId !== pending.requestId) {
        this.fail(new Error('Sidecar response ID did not match the outstanding request.'));
        return;
      }
      pending.resolve(parsed);
    }
    if (this.stdoutBuffer.length > MAX_FRAME_BYTES) this.fail(new Error('Sidecar response exceeded the frame limit.'));
  }

  private onStderr(chunk: Buffer): void {
    this.stderrTail = Buffer.concat([this.stderrTail, chunk]).subarray(-MAX_STDERR_BYTES);
  }

  private fail(error: Error): void {
    this.pending?.reject(error);
    this.pending = undefined;
    this.started = false;
    this.serverCapabilities.clear();
  }

  private async terminate(): Promise<void> {
    const child = this.child;
    this.child = undefined;
    this.started = false;
    this.serverCapabilities.clear();
    this.pending?.reject(new Error('Sidecar process terminated.'));
    this.pending = undefined;
    if (!child) return;
    if (child.exitCode === null && child.signalCode === null) {
      child.kill();
      await Promise.race([
        new Promise<void>(resolve => child.once('exit', () => resolve())),
        delay(1000)
      ]);
      if (child.exitCode === null && child.signalCode === null) child.kill('SIGKILL');
    }
  }
}

interface vscodeDisposable { dispose(): void; }


/** Parse a protocol frame only after rejecting duplicate keys at every object depth. */
const MAX_JSON_NESTING = 128;
const MAX_JSON_OBJECT_MEMBERS = 4_096;
const MAX_JSON_TOTAL_MEMBERS = 16_384;
const MAX_JSON_TOTAL_ARRAY_ELEMENTS = 16_384;

function parseJsonRejectingDuplicateKeys(text: string): unknown {
  let index = 0;
  let totalMembers = 0;
  let totalArrayElements = 0;
  const skipWhitespace = () => {
    while (index < text.length && (text[index] === ' ' || text[index] === '\n' ||
      text[index] === '\r' || text[index] === '\t')) index += 1;
  };
  const parseString = (): string => {
    const start = index;
    if (text[index] !== '"') throw new Error('Expected JSON string.');
    index += 1;
    while (index < text.length) {
      const character = text[index++];
      if (character === '"') return JSON.parse(text.slice(start, index)) as string;
      if (character === '\\') index += 1;
    }
    throw new Error('Unterminated JSON string.');
  };
  const parseValue = (depth = 0): void => {
    if (depth > MAX_JSON_NESTING) throw new Error('JSON nesting limit exceeded.');
    skipWhitespace();
    const character = text[index];
    if (character === '"') {
      parseString();
      return;
    }
    if (character === '{') {
      index += 1;
      skipWhitespace();
      if (text[index] === '}') { index += 1; return; }
      const keys = new Set<string>();
      let objectMembers = 0;
      while (index < text.length) {
        skipWhitespace();
        const key = parseString();
        objectMembers += 1;
        totalMembers += 1;
        if (objectMembers > MAX_JSON_OBJECT_MEMBERS || totalMembers > MAX_JSON_TOTAL_MEMBERS) {
          throw new Error('JSON object member limit exceeded.');
        }
        if (keys.has(key)) throw new Error('Duplicate JSON object key.');
        keys.add(key);
        skipWhitespace();
        if (text[index++] !== ':') throw new Error('Expected JSON object colon.');
        parseValue(depth + 1);
        skipWhitespace();
        const delimiter = text[index++];
        if (delimiter === '}') return;
        if (delimiter !== ',') throw new Error('Expected JSON object delimiter.');
      }
      throw new Error('Unterminated JSON object.');
    }
    if (character === '[') {
      index += 1;
      skipWhitespace();
      if (text[index] === ']') { index += 1; return; }
      while (index < text.length) {
        totalArrayElements += 1;
        if (totalArrayElements > MAX_JSON_TOTAL_ARRAY_ELEMENTS) {
          throw new Error('JSON array element limit exceeded.');
        }
        parseValue(depth + 1);
        skipWhitespace();
        const delimiter = text[index++];
        if (delimiter === ']') return;
        if (delimiter !== ',') throw new Error('Expected JSON array delimiter.');
      }
      throw new Error('Unterminated JSON array.');
    }
    const start = index;
    while (index < text.length && ![' ', '\n', '\r', '\t', ',', ']', '}'].includes(text[index])) index += 1;
    if (index === start) throw new Error('Expected JSON value.');
  };

  parseValue();
  skipWhitespace();
  if (index !== text.length) throw new Error('Unexpected trailing JSON content.');
  // Native parsing remains responsible for full JSON grammar and value construction.
  return JSON.parse(text) as unknown;
}

function snapshotJsonObject(value: JsonObject): JsonObject {
  const ancestors = new Set<object>();
  const validate = (item: unknown): void => {
    if (item === null || typeof item === 'string' || typeof item === 'boolean') return;
    if (typeof item === 'number') {
      if (!Number.isFinite(item)) throw new Error('Proposal must contain only JSON values.');
      return;
    }
    if (typeof item !== 'object') throw new Error('Proposal must contain only JSON values.');
    if (ancestors.has(item)) throw new Error('Proposal must not contain cyclic values.');
    ancestors.add(item);
    try {
      if (Array.isArray(item)) {
        for (let index = 0; index < item.length; index += 1) {
          if (!Object.prototype.hasOwnProperty.call(item, index)) {
            throw new Error('Proposal must not contain sparse arrays.');
          }
          validate(item[index]);
        }
        if (Object.keys(item).length !== item.length) {
          throw new Error('Proposal arrays must not contain extra properties.');
        }
      } else {
        const prototype = Object.getPrototypeOf(item);
        if (prototype !== Object.prototype && prototype !== null) {
          throw new Error('Proposal objects must be plain JSON objects.');
        }
        if (Object.getOwnPropertySymbols(item).length !== 0) {
          throw new Error('Proposal objects must not contain symbol keys.');
        }
        for (const key of Object.keys(item)) {
          const descriptor = Object.getOwnPropertyDescriptor(item, key);
          if (!descriptor || !('value' in descriptor) || !descriptor.enumerable) {
            throw new Error('Proposal objects must contain enumerable data properties only.');
          }
          validate(descriptor.value);
        }
      }
    } finally {
      ancestors.delete(item);
    }
  };
  try {
    validate(value);
    const serialized = JSON.stringify(value);
    if (typeof serialized !== 'string') throw new Error('Proposal is not JSON serializable.');
    const snapshot: unknown = JSON.parse(serialized);
    if (!isObject(snapshot)) throw new Error('Proposal must be a JSON object.');
    return snapshot;
  } catch (error) {
    if (error instanceof Error && /Proposal/.test(error.message)) throw error;
    throw new Error('Proposal must contain only valid JSON values.');
  }
}

function protocolError(response: JsonObject): Error {
  const error = response.error as JsonObject;
  return new Error(`Sidecar request denied (${String(error.code)}).`);
}

function hasExactKeys(value: JsonObject, expected: string[]): boolean {
  const actual = Object.keys(value).sort();
  const wanted = [...expected].sort();
  return actual.length === wanted.length && actual.every((key, index) => key === wanted[index]);
}

function isWorkspaceHandle(value: string): boolean {
  return /^[a-f0-9]{64}$/.test(value);
}

function isSafePortableRelativePath(value: string): boolean {
  if (!value || value.startsWith('/') || value.includes('\\') || value.includes(':') || value.includes('\0')) return false;
  const reserved = new Set([
    'CON', 'PRN', 'AUX', 'NUL',
    'COM1', 'COM2', 'COM3', 'COM4', 'COM5', 'COM6', 'COM7', 'COM8', 'COM9',
    'COM¹', 'COM²', 'COM³', 'LPT1', 'LPT2', 'LPT3', 'LPT4', 'LPT5', 'LPT6', 'LPT7', 'LPT8', 'LPT9',
    'LPT¹', 'LPT²', 'LPT³'
  ]);
  return value.split('/').every(component => {
    if (!component || component === '.' || component === '..' || component.endsWith('.') ||
        component.endsWith(' ') || hasForbiddenPathCharacter(component)) return false;
    const stem = (component.split('.')[0] ?? component).toUpperCase();
    return !reserved.has(stem);
  });
}

function hasForbiddenPathCharacter(value: string): boolean {
  for (const character of value) {
    const code = character.codePointAt(0) ?? 0;
    if (code <= 0x1f || code === 0x7f || '<>"|?*'.includes(character)) return true;
  }
  return false;
}

function throwIfAborted(signal?: AbortSignal): void {
  if (signal?.aborted) throw new Error('Sidecar request cancelled.');
}

function isObject(value: unknown): value is JsonObject {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isValidId(value: string): boolean {
  return value.length >= 1 && value.length <= 128 && /^[A-Za-z0-9._:-]+$/.test(value);
}

function isValidProposalId(value: string): boolean {
  if (value.length < 1 || value.length > 128) return false;
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index);
    const allowed = (code >= 0x41 && code <= 0x5a) ||
      (code >= 0x61 && code <= 0x7a) ||
      (code >= 0x30 && code <= 0x39) ||
      code === 0x2e || code === 0x5f || code === 0x3a || code === 0x2d;
    if (!allowed) return false;
  }
  return true;
}

function delay(milliseconds: number): Promise<void> {
  return new Promise(resolve => setTimeout(resolve, milliseconds));
}
