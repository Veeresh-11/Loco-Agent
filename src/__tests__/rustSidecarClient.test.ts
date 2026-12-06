import { EventEmitter } from 'events';
import { PassThrough } from 'stream';
import type * as cp from 'child_process';
import { RustSidecarClient } from '../core/rustSidecarClient';

class FakeChild extends EventEmitter {
  stdin = new PassThrough();
  stdout = new PassThrough();
  stderr = new PassThrough();
  exitCode: number | null = null;
  signalCode: NodeJS.Signals | null = null;
  killed = false;
  mode: 'normal' | 'wrong-id' | 'wrong-proposal-id' | 'duplicate-envelope-key' | 'duplicate-escaped-envelope-key' | 'duplicate-decision-key' | 'excessive-nesting' | 'exact-object-and-array-budgets' | 'exact-total-member-budget' | 'object-member-limit-plus-one' | 'total-member-limit-plus-one' | 'array-element-limit-plus-one' | 'oversized' | 'stall-evaluate' | 'stall-hello' | 'legacy' | 'bad-capture' = 'normal';
  capabilities = ['proposal_evaluation', 'workspace_registration', 'workspace_capture', 'workspace_revocation'];
  workspaceHandle = 'a'.repeat(64);
  lastHelloRequest?: Record<string, unknown>;
  lastEvaluationProposal?: unknown;

  releaseHello(): void {
    if (!this.lastHelloRequest) throw new Error('No stalled hello request to release.');
    this.mode = 'normal';
    this.stdout.write(Buffer.from(JSON.stringify({
      protocolVersion: '2.0', messageType: 'hello', requestId: this.lastHelloRequest.requestId,
      server: { name: 'loco-rust-authority', version: '0.1.0', capabilities: this.capabilities }
    }) + '\n'));
  }

  constructor() {
    super();
    this.stdin.on('data', (chunk: Buffer) => {
      const request = JSON.parse(chunk.toString('utf8').trim());
      if (request.messageType === 'hello' && this.mode === 'stall-hello') {
        this.lastHelloRequest = request;
        return;
      }
      if (request.messageType === 'evaluate') this.lastEvaluationProposal = request.proposal;
      if (this.mode === 'stall-evaluate' && request.messageType === 'evaluate') return;
      const protocolVersion = this.mode === 'legacy' ? '1.0' : '2.0';
      let response: Record<string, unknown>;
      if (request.messageType === 'hello') {
        response = {
          protocolVersion, messageType: 'hello', requestId: request.requestId,
          server: { name: 'loco-rust-authority', version: '0.1.0', capabilities: this.capabilities }
        };
      } else if (request.messageType === 'evaluate') {
        response = {
          protocolVersion: '2.0', messageType: 'decision',
          requestId: this.mode === 'wrong-id' ? 'wrong' : request.requestId,
          decision: { contractVersion: '1.0', proposalId: this.mode === 'wrong-proposal-id' ? 'p-2' : 'p-1', decision: 'allow', reasonCode: 'POLICY_ALLOWED', message: 'Policy result only.' }
        };
      } else if (request.messageType === 'registerWorkspace') {
        response = { protocolVersion: '2.0', messageType: 'workspaceRegistered', requestId: request.requestId, workspaceHandle: this.workspaceHandle };
      } else if (request.messageType === 'captureWorkspaceFile') {
        response = {
          protocolVersion: '2.0', messageType: 'workspaceFileCaptured', requestId: request.requestId,
          captured: true, byteLength: this.mode === 'bad-capture' ? request.maxBytes + 1 : 17
        };
      } else if (request.messageType === 'revokeWorkspace') {
        response = { protocolVersion: '2.0', messageType: 'workspaceRevoked', requestId: request.requestId, revoked: true };
      } else {
        response = { protocolVersion: '2.0', messageType: 'shutdown', requestId: request.requestId, accepted: true };
      }
      let serialized = JSON.stringify(response);
      if (request.messageType === 'evaluate' && this.mode === 'duplicate-envelope-key') {
        serialized = serialized.replace('"protocolVersion":"2.0"', '"protocolVersion":"2.0","protocolVersion":"2.0"');
      } else if (request.messageType === 'evaluate' && this.mode === 'duplicate-escaped-envelope-key') {
        serialized = serialized.replace('"protocolVersion":"2.0"', '"protocolVersion":"2.0","protocolVers\\u0069on":"2.0"');
      } else if (request.messageType === 'evaluate' && this.mode === 'duplicate-decision-key') {
        serialized = serialized.replace('"proposalId":"p-1"', '"proposalId":"p-1","proposalId":"p-1"');
      } else if (request.messageType === 'evaluate' && this.mode === 'excessive-nesting') {
        const nested = '['.repeat(130) + '0' + ']'.repeat(130);
        serialized = serialized.replace('"decision":{', '"nested":' + nested + ',"decision":{');
      } else if (request.messageType === 'evaluate' && [
        'exact-object-and-array-budgets', 'exact-total-member-budget',
        'object-member-limit-plus-one', 'total-member-limit-plus-one', 'array-element-limit-plus-one'
      ].includes(this.mode)) {
        const objectWithMembers = (count: number): string =>
          '{' + Array.from({ length: count }, (_, index) => '"key' + index + '":0').join(',') + '}';
        const arrayWithElements = (count: number): string =>
          '[' + Array.from({ length: count }, () => 'null').join(',') + ']';
        const injectProbe = (probe: string): void => {
          serialized = serialized.replace(',"decision":', ',"probe":' + probe + ',"decision":');
        };
        if (this.mode === 'exact-object-and-array-budgets') {
          serialized = serialized.replace(',"decision":', ',"probe":' + objectWithMembers(4096) +
            ',"arrayProbe":[' + [8191, 8191].map(arrayWithElements).join(',') + '],"decision":');
        } else if (this.mode === 'exact-total-member-budget') {
          injectProbe('[' + [4096, 4096, 4096, 4086].map(objectWithMembers).join(',') + ']');
        } else if (this.mode === 'object-member-limit-plus-one') {
          injectProbe(objectWithMembers(4097));
        } else if (this.mode === 'total-member-limit-plus-one') {
          injectProbe('[' + [4096, 4096, 4096, 4087].map(objectWithMembers).join(',') + ']');
        } else {
          injectProbe('[' + [8192, 8191].map(arrayWithElements).join(',') + ']');
        }
      }
      const frame = this.mode === 'oversized' && request.messageType === 'evaluate'
        ? Buffer.concat([Buffer.alloc(12 * 1024 * 1024 + 1, 0x61), Buffer.from('\n')])
        : Buffer.from(serialized + '\n');
      this.stdout.write(frame);
    });
  }

  kill(signal?: NodeJS.Signals): boolean {
    this.killed = true;
    this.exitCode = 0;
    this.signalCode = signal ?? null;
    this.emit('exit', this.exitCode, this.signalCode);
    return true;
  }
}

describe('RustSidecarClient protocol v2', () => {
  let child: FakeChild;
  let client: RustSidecarClient;

  beforeEach(() => {
    child = new FakeChild();
    client = new RustSidecarClient({
      resolveExecutable: () => '/extension/bin/loco-authority',
      extensionVersion: '0.1.0',
      spawnProcess: () => child as unknown as cp.ChildProcessWithoutNullStreams,
      sleep: async () => undefined
    });
  });

  afterEach(async () => client.shutdown());

  it.each(['p-1\n', 'p-1\r', 'p-1\u2028', 'p-1\u2029'])(
    'rejects proposal IDs with trailing line terminators before transport (%s)',
    async proposalId => {
      await expect(client.evaluate({ contractVersion: '1.0', proposalId }))
        .rejects.toThrow(/proposal identifier is invalid/i);
      expect(child.killed).toBe(false);
    }
  );

  it('rejects escaped-equivalent duplicate envelope keys', async () => {
    child.mode = 'duplicate-escaped-envelope-key';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/invalid UTF-8 or JSON frame/i);
    expect(child.killed).toBe(true);
  });

  it('rejects JSON nesting deeper than the Rust authority limit', async () => {
    child.mode = 'excessive-nesting';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/invalid UTF-8 or JSON frame/i);
    expect(child.killed).toBe(true);
  });

  it('sends the immutable proposal snapshot captured before a cold-start handshake', async () => {
    child.mode = 'stall-hello';
    const proposal = {
      contractVersion: '1.0',
      proposalId: 'p-1',
      action: { kind: 'write', path: 'original.txt' }
    };
    const pending = client.evaluate(proposal);
    await new Promise(resolve => setImmediate(resolve));
    proposal.proposalId = 'p-2';
    proposal.action.path = 'mutated.txt';
    child.releaseHello();

    await expect(pending).resolves.toMatchObject({ proposalId: 'p-1' });
    expect(child.lastEvaluationProposal).toEqual({
      contractVersion: '1.0',
      proposalId: 'p-1',
      action: { kind: 'write', path: 'original.txt' }
    });
  });

  it('rejects cyclic and non-JSON proposal values before starting the sidecar', async () => {
    const cyclic: Record<string, unknown> = { proposalId: 'p-1' };
    cyclic.self = cyclic;
    await expect(client.evaluate(cyclic)).rejects.toThrow(/cyclic/i);
    await expect(client.evaluate({ proposalId: 'p-1', invalid: undefined }))
      .rejects.toThrow(/JSON values/i);
    expect(child.lastHelloRequest).toBeUndefined();
    expect(child.killed).toBe(false);
  });

  it('requires a v2 handshake and correlates a policy decision', async () => {
    const decision = await client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' });
    expect(decision.decision).toBe('allow');
    expect(decision.proposalId).toBe('p-1');
    expect(client.hasCapability('workspace_capture')).toBe(true);
  });

  it('registers, captures and revokes a workspace using opaque handles', async () => {
    const handle = await client.registerWorkspace('/workspace/project', 'project');
    expect(handle).toBe(child.workspaceHandle);
    await expect(client.captureWorkspaceFile(handle, 'src/main.rs', 1024))
      .resolves.toEqual({ captured: true, byteLength: 17 });
    await expect(client.revokeWorkspace(handle)).resolves.toBeUndefined();
  });

  it('sends a strict v2 handshake and does not downgrade to v1', async () => {
    child.mode = 'legacy';
    await expect(client.start()).rejects.toThrow(/protocol envelope/i);
    expect(child.killed).toBe(true);
  });

  it('exposes runtime capabilities and clears them on shutdown', async () => {
    child.capabilities.push('macos_fcntl_getpath_nofirmlink', 'macos_attr_cmnex_nofirmlinkpath');
    expect(client.hasCapability('macos_fcntl_getpath_nofirmlink')).toBe(false);
    await client.start();
    expect(client.hasCapability('proposal_evaluation')).toBe(true);
    expect(client.hasCapability('macos_fcntl_getpath_nofirmlink')).toBe(true);
    expect(client.hasCapability('macos_attr_cmnex_nofirmlinkpath')).toBe(true);
    expect(client.hasCapability('unknown_capability')).toBe(false);
    await client.shutdown();
    expect(client.hasCapability('macos_fcntl_getpath_nofirmlink')).toBe(false);
  });

  it('fails closed when the sidecar advertises malformed capabilities', async () => {
    child.capabilities = ['proposal_evaluation', 'bad-capability'];
    await expect(client.start()).rejects.toThrow(/handshake/i);
  });

  it('clears runtime capabilities when the sidecar exits unexpectedly', async () => {
    await client.start();
    expect(client.hasCapability('workspace_registration')).toBe(true);
    child.exitCode = 2;
    child.emit('exit', 2, null);
    expect(client.hasCapability('workspace_registration')).toBe(false);
  });

  it('fails closed on a mismatched response ID', async () => {
    child.mode = 'wrong-id';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/response ID/i);
  });

  it('rejects a validly shaped decision for a different proposal', async () => {
    child.mode = 'wrong-proposal-id';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/invalid sidecar decision payload/i);
    expect(child.killed).toBe(true);
  });

  it('rejects duplicate keys in the protocol envelope', async () => {
    child.mode = 'duplicate-envelope-key';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/invalid UTF-8 or JSON frame/i);
    expect(child.killed).toBe(true);
  });

  it('rejects duplicate keys in nested decision payloads', async () => {
    child.mode = 'duplicate-decision-key';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/invalid UTF-8 or JSON frame/i);
    expect(child.killed).toBe(true);
  });

  it('accepts exact per-object, total-member, and array-element budgets', async () => {
    child.mode = 'exact-object-and-array-budgets';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .resolves.toMatchObject({ proposalId: 'p-1' });
    await client.shutdown();

    child = new FakeChild();
    client = new RustSidecarClient({
      resolveExecutable: () => '/extension/bin/loco-authority',
      extensionVersion: '0.1.0',
      spawnProcess: () => child as unknown as cp.ChildProcessWithoutNullStreams,
      sleep: async () => undefined
    });
    child.mode = 'exact-total-member-budget';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .resolves.toMatchObject({ proposalId: 'p-1' });
  });

  it.each([
    'object-member-limit-plus-one',
    'total-member-limit-plus-one',
    'array-element-limit-plus-one'
  ] as const)('rejects JSON parser resource budget overflow: %s', async mode => {
    child.mode = mode;
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/invalid UTF-8 or JSON frame/i);
    expect(child.killed).toBe(true);
  });

  it('rejects oversized stdout frames', async () => {
    child.mode = 'oversized';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/frame limit/i);
  });

  it('validates workspace handles, portable paths and capture limits before transport', async () => {
    await expect(client.captureWorkspaceFile('not-a-handle', 'src/main.rs', 1024))
      .rejects.toThrow(/handle/i);
    await expect(client.captureWorkspaceFile('a'.repeat(64), '../secret', 1024))
      .rejects.toThrow(/path/i);
    await expect(client.captureWorkspaceFile('a'.repeat(64), 'src/CON.txt', 1024))
      .rejects.toThrow(/path/i);
    await expect(client.captureWorkspaceFile('a'.repeat(64), 'src/main.rs', 10 * 1024 * 1024 + 1))
      .rejects.toThrow(/byte limit/i);
    expect(child.killed).toBe(false);
  });

  it('rejects malformed capture acknowledgements and never exposes content', async () => {
    child.mode = 'bad-capture';
    const handle = await client.registerWorkspace('/workspace/project');
    await expect(client.captureWorkspaceFile(handle, 'src/main.rs', 10))
      .rejects.toThrow(/acknowledgement/i);
  });

  it('rejects non-absolute and oversized workspace selections locally', async () => {
    await expect(client.registerWorkspace('relative/project')).rejects.toThrow(/absolute path/i);
    await expect(client.registerWorkspace('/' + 'x'.repeat(4096))).rejects.toThrow(/absolute path/i);
    expect(child.killed).toBe(false);
  });

  it('terminates the child when an evaluation is cancelled', async () => {
    child.mode = 'stall-evaluate';
    const controller = new AbortController();
    const pending = client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }, controller.signal);
    await new Promise(resolve => setImmediate(resolve));
    controller.abort();
    await expect(pending).rejects.toThrow(/cancelled/i);
    expect(child.killed).toBe(true);
  });

  it('fails an in-flight request when the child exits unexpectedly', async () => {
    child.mode = 'stall-evaluate';
    const pending = client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' });
    await new Promise(resolve => setImmediate(resolve));
    child.exitCode = 2;
    child.emit('exit', 2, null);
    await expect(pending).rejects.toThrow(/exited unexpectedly/i);
  });

  it('times out and terminates a child that never completes the handshake', async () => {
    child.mode = 'stall-hello';
    client = new RustSidecarClient({
      resolveExecutable: () => '/extension/bin/loco-authority',
      extensionVersion: '0.1.0',
      handshakeTimeoutMs: 20,
      spawnProcess: () => child as unknown as cp.ChildProcessWithoutNullStreams,
      sleep: async () => undefined
    });
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/timed out/i);
    expect(child.killed).toBe(true);
  });

  it('times out an evaluation and does not replay it', async () => {
    child.mode = 'stall-evaluate';
    client = new RustSidecarClient({
      resolveExecutable: () => '/extension/bin/loco-authority',
      extensionVersion: '0.1.0',
      requestTimeoutMs: 20,
      spawnProcess: () => child as unknown as cp.ChildProcessWithoutNullStreams,
      sleep: async () => undefined
    });
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/timed out/i);
    expect(child.killed).toBe(true);
  });

  it('acknowledges graceful shutdown', async () => {
    await client.start();
    await client.shutdown();
    expect(child.killed).toBe(true);
  });

  it('rejects concurrent requests instead of multiplexing', async () => {
    const first = client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' });
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-2' }))
      .rejects.toThrow(/already in progress/i);
    await expect(first).resolves.toMatchObject({ proposalId: 'p-1' });
  });
});
