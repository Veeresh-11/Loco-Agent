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
  killDelayMs = 0;
  ignoreGracefulKill = false;
  ignoreForcedKill = false;
  exitListenersAtKill: number[] = [];
  mode: 'normal' | 'wrong-id' | 'oversized' | 'stall-evaluate' | 'stall-hello' | 'bad-handshake-envelope' = 'normal';
  decisionProposalId: string | null = null;
  capabilities = ['proposal_evaluation'];

  constructor() {
    super();
    this.stdin.on('data', (chunk: Buffer) => {
      const request = JSON.parse(chunk.toString('utf8').trim());
      if ((this.mode === 'stall-evaluate' && request.messageType === 'evaluate') ||
          (this.mode === 'stall-hello' && request.messageType === 'hello')) return;
      let response: Record<string, unknown>;
      if (request.messageType === 'hello') {
        response = {
          protocolVersion: this.mode === 'bad-handshake-envelope' ? '2.0' : '1.0', messageType: 'hello', requestId: request.requestId,
          server: { name: 'loco-rust-authority', version: '0.1.0', capabilities: this.capabilities }
        };
      } else if (request.messageType === 'evaluate') {
        response = {
          protocolVersion: '1.0', messageType: 'decision',
          requestId: this.mode === 'wrong-id' ? 'wrong' : request.requestId,
          decision: { contractVersion: '1.0', proposalId: this.decisionProposalId ?? request.proposal.proposalId, decision: 'allow', reasonCode: 'POLICY_ALLOWED', message: 'Proposal accepted for evaluation only.' }
        };
      } else {
        response = { protocolVersion: '1.0', messageType: 'shutdown', requestId: request.requestId, accepted: true };
      }
      const frame = this.mode === 'oversized' && request.messageType === 'evaluate'
        ? Buffer.concat([Buffer.alloc(12 * 1024 * 1024 + 1, 0x61), Buffer.from('\n')])
        : Buffer.from(JSON.stringify(response) + '\n');
      this.stdout.write(frame);
    });
  }

  kill(signal?: NodeJS.Signals): boolean {
    this.exitListenersAtKill.push(this.listenerCount('exit'));
    this.killed = true;
    if ((!signal && this.ignoreGracefulKill) || (signal === 'SIGKILL' && this.ignoreForcedKill)) return true;
    this.signalCode = signal ?? null;
    const finish = () => {
      this.exitCode = 0;
      this.emit('exit', this.exitCode, this.signalCode);
    };
    if (this.killDelayMs > 0) setTimeout(finish, this.killDelayMs);
    else finish();
    return true;
  }
}

describe('RustSidecarClient', () => {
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

  afterEach(async () => {
    // The forced-termination failure case intentionally leaves its fake child
    // alive and asserts the persistent failure; do not re-run shutdown as
    // implicit cleanup and turn that expected failure into a teardown failure.
    if (child.ignoreForcedKill) return;
    await client.shutdown();
  });

  it('requires handshake and correlates a proposal decision', async () => {
    const decision = await client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' });
    expect(decision.decision).toBe('allow');
    expect(decision.proposalId).toBe('p-1');
  });

  it('terminates an idle child after an unsolicited invalid protocol frame', async () => {
    await client.evaluate({ contractVersion: '1.0', proposalId: 'p-idle' });
    expect(child.killed).toBe(false);
    child.stdout.write(Buffer.from('{"protocolVersion":"2.0","requestId":"unsolicited"}\n'));
    await new Promise(resolve => setImmediate(resolve));
    expect(child.killed).toBe(true);
    expect(client.hasCapability('proposal_evaluation')).toBe(false);
  });

  it('awaits an already-running termination when shutdown is called', async () => {
    child.killDelayMs = 30;
    await client.evaluate({ contractVersion: '1.0', proposalId: 'p-shutdown-race' });
    child.stdout.write(Buffer.from('{"protocolVersion":"2.0","requestId":"unsolicited"}\n'));
    await new Promise(resolve => setImmediate(resolve));
    expect(child.killed).toBe(true);
    expect(child.exitCode).toBeNull();
    await client.shutdown();
    expect(child.exitCode).toBe(0);
  });

  it('waits for child exit after forced termination escalation', async () => {
    child.ignoreGracefulKill = true;
    child.killDelayMs = 30;
    await client.start();
    await client.shutdown();
    expect(child.signalCode).toBe('SIGKILL');
    expect(child.exitCode).toBe(0);
  });

  it('subscribes to exit before graceful and forced kill signals', async () => {
    child.ignoreGracefulKill = true;
    await client.start();
    await client.shutdown();
    expect(child.exitListenersAtKill.length).toBe(2);
    expect(child.exitListenersAtKill.every(count => count >= 2)).toBe(true);
  });

  it('retains failed termination and refuses restart when the child will not exit', async () => {
    child.ignoreGracefulKill = true;
    child.ignoreForcedKill = true;
    await client.start();
    await expect(client.shutdown()).rejects.toThrow(/did not exit after forced termination/i);
    await expect(client.start()).rejects.toThrow(/did not exit after forced termination/i);
  });

  it('waits for failed-child termination before starting a replacement', async () => {
    const first = new FakeChild();
    const second = new FakeChild();
    first.killDelayMs = 30;
    let spawnCount = 0;
    const restartClient = new RustSidecarClient({
      resolveExecutable: () => '/extension/bin/loco-authority',
      extensionVersion: '0.1.0',
      spawnProcess: () => (++spawnCount === 1 ? first : second) as unknown as cp.ChildProcessWithoutNullStreams,
      sleep: async () => undefined
    });
    await restartClient.start();
    first.stdout.write(Buffer.from('{"protocolVersion":"2.0","requestId":"unsolicited"}\n'));
    await new Promise(resolve => setImmediate(resolve));
    expect(first.killed).toBe(true);
    expect(first.exitCode).toBeNull();
    await restartClient.start();
    expect(first.exitCode).toBe(0);
    expect(spawnCount).toBe(2);
    expect(second.killed).toBe(false);
    await restartClient.shutdown();
  });

  it('shares one in-flight startup handshake across concurrent start calls', async () => {
    let spawnCount = 0;
    const concurrentClient = new RustSidecarClient({
      resolveExecutable: () => '/extension/bin/loco-authority',
      extensionVersion: '0.1.0',
      spawnProcess: () => {
        spawnCount += 1;
        return child as unknown as cp.ChildProcessWithoutNullStreams;
      },
      sleep: async () => undefined
    });

    await Promise.all([concurrentClient.start(), concurrentClient.start()]);
    expect(spawnCount).toBe(1);
    expect(child.killed).toBe(false);
    await concurrentClient.shutdown();
  });

  it.each(['p-1\n', 'p-1\r', 'p-1\u2028', 'p-1\u2029'])(
    'rejects proposal IDs with trailing line terminators before transport (%s)',
    async proposalId => {
      await expect(client.evaluate({ contractVersion: '1.0', proposalId }))
        .rejects.toThrow(/invalid proposal ID/i);
      expect(child.killed).toBe(false);
    }
  );

  it.each(['a', 'A_1.z-9:x', 'x'.repeat(128)])(
    'accepts valid ASCII proposal ID boundaries (%s)',
    async proposalId => {
      const decision = await client.evaluate({ contractVersion: '1.0', proposalId });
      expect(decision.proposalId).toBe(proposalId);
    }
  );

  it('exposes optional runtime capabilities and clears them on shutdown', async () => {
    child.capabilities.push('macos_fcntl_getpath_nofirmlink', 'macos_attr_cmnex_nofirmlinkpath');
    expect(client.hasCapability('macos_fcntl_getpath_nofirmlink')).toBe(false);
    await client.start();
    expect(client.hasCapability('proposal_evaluation')).toBe(true);
    expect(client.hasCapability('macos_fcntl_getpath_nofirmlink')).toBe(true);
    expect(client.hasCapability('macos_attr_cmnex_nofirmlinkpath')).toBe(true);
    expect(client.hasCapability('unknown_capability')).toBe(false);
    await client.shutdown();
    expect(client.hasCapability('macos_fcntl_getpath_nofirmlink')).toBe(false);
    expect(client.hasCapability('macos_attr_cmnex_nofirmlinkpath')).toBe(false);
  });

  it('fails closed when the sidecar advertises malformed capabilities', async () => {
    child.capabilities = ['proposal_evaluation', 'bad-capability'];
    await expect(client.start()).rejects.toThrow(/handshake/i);
  });

  it('terminates the child when the handshake envelope is invalid', async () => {
    child.mode = 'bad-handshake-envelope';
    await expect(client.start()).rejects.toThrow(/invalid protocol envelope/i);
    expect(child.killed).toBe(true);
    expect(client.hasCapability('proposal_evaluation')).toBe(false);
  });

  it('clears runtime capabilities when the sidecar exits unexpectedly', async () => {
    child.capabilities.push('macos_fcntl_getpath_nofirmlink');
    await client.start();
    expect(client.hasCapability('macos_fcntl_getpath_nofirmlink')).toBe(true);
    child.exitCode = 2;
    child.emit('exit', 2, null);
    expect(client.hasCapability('macos_fcntl_getpath_nofirmlink')).toBe(false);
  });

  it('fails closed on a mismatched response ID', async () => {
    child.mode = 'wrong-id';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/response ID/i);
  });

  it('rejects a decision bound to a different proposal ID and terminates the sidecar', async () => {
    child.decisionProposalId = 'p-2';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/proposal ID/i);
    expect(child.killed).toBe(true);
  });

  it('rejects oversized stdout frames', async () => {
    child.mode = 'oversized';
    await expect(client.evaluate({ contractVersion: '1.0', proposalId: 'p-1' }))
      .rejects.toThrow(/frame limit/i);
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
