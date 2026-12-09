import * as fs from 'fs';
import * as path from 'path';
import { EventEmitter } from 'events';
import { PassThrough } from 'stream';
import type * as cp from 'child_process';
import { RustSidecarClient } from '../core/rustSidecarClient';

class BoundaryTestChild extends EventEmitter {
  stdin = new PassThrough();
  stdout = new PassThrough();
  stderr = new PassThrough();
  exitCode: number | null = null;
  signalCode: NodeJS.Signals | null = null;
  killed = false;

  constructor() {
    super();
    this.stdin.on('data', (chunk: Buffer) => {
      const request = JSON.parse(chunk.toString('utf8').trim()) as {
        messageType: string;
        requestId: string;
      };
      let response: Record<string, unknown>;
      if (request.messageType === 'hello') {
        response = {
          protocolVersion: '2.0',
          messageType: 'hello',
          requestId: request.requestId,
          server: {
            name: 'loco-rust-authority',
            version: '0.1.0',
            capabilities: [
              'proposal_evaluation',
              'workspace_registration',
              'workspace_capture',
              'workspace_revocation'
            ]
          }
        };
      } else if (request.messageType === 'captureWorkspaceFile') {
        response = {
          protocolVersion: '2.0',
          messageType: 'workspaceFileCaptured',
          requestId: request.requestId,
          captured: true,
          byteLength: 1
        };
      } else {
        response = {
          protocolVersion: '2.0',
          messageType: 'shutdown',
          requestId: request.requestId,
          accepted: true
        };
      }
      this.stdout.write(Buffer.from(JSON.stringify(response) + '\n', 'utf8'));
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

describe('RustSidecarClient relative path UTF-8 byte limit', () => {
  let child: BoundaryTestChild;
  let client: RustSidecarClient;
  let spawnCalls: number;

  beforeEach(() => {
    child = new BoundaryTestChild();
    spawnCalls = 0;
    client = new RustSidecarClient({
      resolveExecutable: () => '/extension/bin/loco-authority',
      extensionVersion: '0.1.0',
      spawnProcess: () => {
        spawnCalls += 1;
        return child as unknown as cp.ChildProcessWithoutNullStreams;
      },
      sleep: async () => undefined
    });
  });

  afterEach(async () => client.shutdown());

  const loadVectors = () => {
    const fixturePath = path.join(process.cwd(), 'contracts', 'authority-protocol-v2-relative-path-vectors.json');
    return JSON.parse(fs.readFileSync(fixturePath, 'utf8')) as {
      maxUtf8Bytes: number;
      cases: Array<{ name: string; path: string; utf8Bytes: number; valid: boolean }>;
      maxComponentUtf8Bytes: number;
      componentCases: Array<{ name: string; path: string; component: string; componentUtf8Bytes: number; valid: boolean }>;
    };
  };

  it('accepts shared ASCII and multibyte vectors at the UTF-8 byte boundary', async () => {
    const fixture = loadVectors();
    expect(fixture.maxUtf8Bytes).toBe(4096);
    const handle = 'a'.repeat(64);
    for (const vector of fixture.cases.filter(item => item.valid)) {
      expect(Buffer.byteLength(vector.path, 'utf8')).toBe(vector.utf8Bytes);
      await expect(client.captureWorkspaceFile(handle, vector.path, 1))
        .resolves.toEqual({ captured: true, byteLength: 1 });
    }
  });

  it('accepts and rejects shared per-component UTF-8 boundary vectors', async () => {
    const fixture = loadVectors();
    expect(fixture.maxComponentUtf8Bytes).toBe(255);
    const handle = 'a'.repeat(64);
    for (const vector of fixture.componentCases.filter(item => item.valid)) {
      expect(Buffer.byteLength(vector.component, 'utf8')).toBe(vector.componentUtf8Bytes);
      await expect(client.captureWorkspaceFile(handle, vector.path, 1))
        .resolves.toEqual({ captured: true, byteLength: 1 });
    }
    for (const vector of fixture.componentCases.filter(item => !item.valid)) {
      expect(Buffer.byteLength(vector.component, 'utf8')).toBe(vector.componentUtf8Bytes);
      await expect(client.captureWorkspaceFile(handle, vector.path, 1))
        .rejects.toThrow(/relative path is invalid/i);
    }
  });

  it('rejects shared over-limit vectors before starting or sending to the sidecar', async () => {
    const fixture = loadVectors();
    const handle = 'a'.repeat(64);
    for (const vector of fixture.cases.filter(item => !item.valid)) {
      expect(Buffer.byteLength(vector.path, 'utf8')).toBe(vector.utf8Bytes);
      await expect(client.captureWorkspaceFile(handle, vector.path, 1))
        .rejects.toThrow(/relative path is invalid/i);
    }
    expect(spawnCalls).toBe(0);
  });
});
