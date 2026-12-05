export type StreamFormat = 'openai-sse' | 'ollama-ndjson';

export const MAX_STREAM_LINE_BYTES = 64 * 1024;
export const MAX_STREAM_EVENT_BYTES = 256 * 1024;
export const MAX_STREAM_TOTAL_BYTES = 8 * 1024 * 1024;
export const MAX_ERROR_BODY_BYTES = 500;

function extractText(payload: unknown, format: StreamFormat): string {
  if (!payload || typeof payload !== 'object') return '';
  const value = payload as any;
  if (format === 'openai-sse') {
    const content = value?.choices?.[0]?.delta?.content;
    if (typeof content === 'string') return content;
    if (Array.isArray(content)) return content.map((part: any) => typeof part?.text === 'string' ? part.text : '').join('');
    return '';
  }
  const content = value?.message?.content ?? value?.response;
  return typeof content === 'string' ? content : '';
}

async function readErrorPrefix(response: Response): Promise<string> {
  if (!response.body) return '';
  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  const chunks: Uint8Array[] = [];
  let total = 0;
  try {
    while (total < MAX_ERROR_BODY_BYTES) {
      const { value, done } = await reader.read();
      if (done) break;
      const accepted = value.subarray(0, MAX_ERROR_BODY_BYTES - total);
      if (accepted.length) { chunks.push(accepted); total += accepted.length; }
      if (accepted.length < value.length || total >= MAX_ERROR_BODY_BYTES) {
        await reader.cancel('Error response prefix limit reached.');
        break;
      }
    }
  } finally {
    reader.releaseLock();
  }
  const bounded = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) { bounded.set(chunk, offset); offset += chunk.length; }
  return decoder.decode(bounded);
}

/** Consume OpenAI SSE or Ollama NDJSON with strict resource caps. */
export async function consumeModelStream(response: Response, format: StreamFormat, onChunk: (chunk: string) => void): Promise<void> {
  if (!response.ok) {
    const detail = await readErrorPrefix(response);
    throw new Error(`Streaming request failed (${response.status}): ${detail}`);
  }
  if (!response.body) throw new Error('Streaming response did not include a readable body.');
  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let buffer = '';
  let dataLines: string[] = [];
  let eventBytes = 0;
  let totalBytes = 0;

  const checkLine = (line: string): void => {
    if (Buffer.byteLength(line, 'utf8') > MAX_STREAM_LINE_BYTES) throw new Error('Provider stream exceeded the maximum line size.');
  };
  const emitPayload = (raw: string): void => {
    const data = raw.trim();
    if (!data || data === '[DONE]') return;
    if (Buffer.byteLength(data, 'utf8') > MAX_STREAM_EVENT_BYTES) throw new Error('Provider stream exceeded the maximum event size.');
    try {
      const chunk = extractText(JSON.parse(data), format);
      if (chunk) onChunk(chunk);
    } catch (error) {
      if (error instanceof SyntaxError) throw new Error('Provider returned malformed streaming JSON.');
      throw error;
    }
  };
  const processLine = (line: string): void => {
    checkLine(line);
    const value = line.replace(/\r$/, '');
    if (format === 'openai-sse') {
      if (value.startsWith('data:')) {
        const data = value.slice(5).trimStart();
        eventBytes += Buffer.byteLength(data, 'utf8');
        if (eventBytes > MAX_STREAM_EVENT_BYTES) throw new Error('Provider stream exceeded the maximum event size.');
        dataLines.push(data);
      } else if (!value && dataLines.length) {
        emitPayload(dataLines.join('\n'));
        dataLines = [];
        eventBytes = 0;
      }
    } else if (value.trim()) emitPayload(value);
  };

  try {
    while (true) {
      const { value, done } = await reader.read();
      if (value?.length) {
        totalBytes += value.length;
        if (totalBytes > MAX_STREAM_TOTAL_BYTES) throw new Error('Provider stream exceeded the maximum total response size.');
      }
      buffer += decoder.decode(value, { stream: !done });
      const lines = buffer.split('\n');
      buffer = lines.pop() ?? '';
      checkLine(buffer);
      for (const line of lines) processLine(line);
      if (done) break;
    }
    if (buffer) processLine(buffer);
    if (dataLines.length) emitPayload(dataLines.join('\n'));
  } catch (error) {
    try { await reader.cancel(error); } catch { /* Preserve original failure. */ }
    throw error;
  } finally {
    reader.releaseLock();
  }
}

export async function fetchModelStream(url: string, init: RequestInit, format: StreamFormat, onChunk: (chunk: string) => void): Promise<void> {
  const response = await fetch(url, init);
  await consumeModelStream(response, format, onChunk);
}
