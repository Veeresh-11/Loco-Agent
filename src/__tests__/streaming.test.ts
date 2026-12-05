import { consumeModelStream, MAX_ERROR_BODY_BYTES, MAX_STREAM_EVENT_BYTES, MAX_STREAM_LINE_BYTES, MAX_STREAM_TOTAL_BYTES } from '../providers/streaming';

function responseFrom(chunks: string[], status = 200): Response {
  const encoder = new TextEncoder();
  const body = new ReadableStream<Uint8Array>({
    start(controller) { for (const chunk of chunks) controller.enqueue(encoder.encode(chunk)); controller.close(); }
  });
  return new Response(body, { status });
}

describe('consumeModelStream', () => {
  it('emits OpenAI SSE deltas and ignores [DONE]', async () => {
    const chunks: string[] = [];
    await consumeModelStream(responseFrom(['data: {"choices":[{"delta":{"content":"Hello"}}]}\n\n','data: {"choices":[{"delta":{"content":" world"}}]}\n\n','data: [DONE]\n\n']), 'openai-sse', chunk => chunks.push(chunk));
    expect(chunks).toEqual(['Hello', ' world']);
  });
  it('handles SSE records split across transport chunks', async () => {
    const chunks: string[] = [];
    await consumeModelStream(responseFrom(['data: {"choices":[{"delta":{"content":"spl','it"}}]}\n\n']), 'openai-sse', chunk => chunks.push(chunk));
    expect(chunks).toEqual(['split']);
  });
  it('emits Ollama NDJSON message and response fields', async () => {
    const chunks: string[] = [];
    await consumeModelStream(responseFrom(['{"message":{"content":"A"}}\n{"response":"B","done":true}\n']), 'ollama-ndjson', chunk => chunks.push(chunk));
    expect(chunks).toEqual(['A', 'B']);
  });
  it('limits unsuccessful response details and cancels the body', async () => {
    let cancelled = false;
    const body = new ReadableStream<Uint8Array>({
      pull(controller) { controller.enqueue(new Uint8Array(1024).fill(65)); },
      cancel() { cancelled = true; }
    });
    await expect(consumeModelStream(new Response(body, { status: 503 }), 'openai-sse', () => undefined))
      .rejects.toThrow(`Streaming request failed (503): ${'A'.repeat(MAX_ERROR_BODY_BYTES)}`);
    expect(cancelled).toBe(true);
  });
  it('rejects malformed JSON and cancels the provider stream', async () => {
    let cancelled = false;
    const body = new ReadableStream<Uint8Array>({
      start(controller) { controller.enqueue(new TextEncoder().encode('data: {bad}\\n\\n')); },
      cancel() { cancelled = true; }
    });
    await expect(consumeModelStream(new Response(body), 'openai-sse', () => undefined)).rejects.toThrow('Provider returned malformed streaming JSON.');
    expect(cancelled).toBe(true);
  });
  it('rejects an oversized line', async () => {
    await expect(consumeModelStream(responseFrom(['x'.repeat(MAX_STREAM_LINE_BYTES + 1)]), 'ollama-ndjson', () => undefined)).rejects.toThrow('maximum line size');
  });
  it('rejects an SSE event exceeding the event budget', async () => {
    const line = 'data: ' + 'x'.repeat(60 * 1024) + '\n';
    await expect(consumeModelStream(responseFrom([line.repeat(5) + '\n']), 'openai-sse', () => undefined))
      .rejects.toThrow('maximum event size');
  });
  it('rejects a response exceeding the total byte budget', async () => {
    await expect(consumeModelStream(responseFrom([' '.repeat(MAX_STREAM_TOTAL_BYTES + 1)]), 'ollama-ndjson', () => undefined)).rejects.toThrow('maximum total response size');
  });
  it('cancels the response if the consumer callback throws', async () => {
    let cancelled = false;
    const body = new ReadableStream<Uint8Array>({
      start(controller) { controller.enqueue(new TextEncoder().encode('{"response":"x"}\\n')); },
      cancel() { cancelled = true; }
    });
    await expect(consumeModelStream(new Response(body), 'ollama-ndjson', () => { throw new Error('consumer failed'); })).rejects.toThrow('consumer failed');
    expect(cancelled).toBe(true);
  });
});
