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

  beforeEach(() => {
    child = new BoundaryTestChild();
    client = new RustSidecarClient({
      resolveExecutable: () => '/extension/bin/loco-authority',
      extensionVersion: '0.1.0',
      spawnProcess: () => child as unknown as cp.ChildProcessWithoutNullStreams,
      sleep: async () => undefined
    });
  });

  afterEach(async () => client.shutdown());

  it('accepts ASCII and multibyte paths at exactly 4,096 UTF-8 bytes', async () => {
    const handle = 'a'.repeat(64);
    await expect(client.captureWorkspaceFile(handle, 'a'.repeat(4096), 1))
      .resolves.toEqual({ captured: true, byteLength: 1 });
    await expect(client.captureWorkspaceFile(handle, 'é'.repeat(2048), 1))
      .resolves.toEqual({ captured: true, byteLength: 1 });
  });

  it('rejects paths above 4,096 UTF-8 bytes before starting or sending to the sidecar', async () => {
    const handle = 'a'.repeat(64);
    await expect(client.captureWorkspaceFile(handle, 'a'.repeat(4097), 1))
      .rejects.toThrow(/relative path is invalid/i);
    await expect(client.captureWorkspaceFile(handle, 'é'.repeat(2048) + 'a', 1))
      .rejects.toThrow(/relative path is invalid/i);
    expect(child.killed).toBe(false);
  });
});
