export interface RetrievalEvaluationCase {
  id: string;
  query: string;
  relevantPaths: string[];
}

export interface RetrievalEvaluationResult {
  caseId: string;
  retrievedPaths: string[];
  relevantCount: number;
  retrievedRelevantCount: number;
  recallAtK: number;
  precisionAtK: number;
  reciprocalRank: number;
}

export interface RetrievalEvaluationSummary {
  cases: number;
  recallAtK: number;
  precisionAtK: number;
  meanReciprocalRank: number;
  results: RetrievalEvaluationResult[];
}

/** Evaluate a retrieval implementation against explicitly labelled relevant paths. */
export async function evaluateRetrieval(
  dataset: RetrievalEvaluationCase[],
  retrieve: (query: string, topK: number) => Promise<Array<{ path: string }>>,
  topK = 5
): Promise<RetrievalEvaluationSummary> {
  if (!Number.isInteger(topK) || topK < 1) throw new Error('topK must be a positive integer.');
  if (!dataset.length) throw new Error('Retrieval evaluation dataset must not be empty.');

  const ids = new Set<string>();
  const results: RetrievalEvaluationResult[] = [];
  for (const item of dataset) {
    if (!item.id.trim() || ids.has(item.id)) throw new Error(`Evaluation case id is empty or duplicated: ${item.id}`);
    ids.add(item.id);
    const relevant = new Set(item.relevantPaths.map(normalizePath));
    if (!item.query.trim() || !relevant.size) throw new Error(`Evaluation case ${item.id} requires a query and relevant paths.`);
    const retrieved = await retrieve(item.query, topK);
    // Count unique files only. Duplicate retrieval entries must not inflate recall,
    // precision, or reciprocal-rank scores.
    const paths = Array.from(new Set(retrieved.map(entry => normalizePath(entry.path)))).slice(0, topK);
    const relevantIndices = paths.map((path, index) => relevant.has(path) ? index + 1 : 0).filter(Boolean);
    const count = relevantIndices.length;
    results.push({
      caseId: item.id,
      retrievedPaths: paths,
      relevantCount: relevant.size,
      retrievedRelevantCount: count,
      recallAtK: count / relevant.size,
      precisionAtK: count / topK,
      reciprocalRank: relevantIndices.length ? 1 / Math.min(...relevantIndices) : 0
    });
  }

  return {
    cases: results.length,
    recallAtK: average(results.map(result => result.recallAtK)),
    precisionAtK: average(results.map(result => result.precisionAtK)),
    meanReciprocalRank: average(results.map(result => result.reciprocalRank)),
    results
  };
}

/**
 * Normalize path aliases without allowing a relative parent traversal to erase
 * its root. Absolute roots are retained so an outside absolute path cannot
 * collide with an unrelated repository-relative path.
 */
function normalizePath(input: string): string {
  if (typeof input !== 'string' || input.length === 0 || /[\u0000-\u001f\u007f]/.test(input)) {
    throw new Error('Retrieval paths must be non-empty and contain no control characters.');
  }

  const path = input.replace(/\\/g, '/');
  let prefix = '';
  let remainder = path;
  let protectedSegments = 0;

  if (path.startsWith('//')) {
    const parts = path.slice(2).split('/');
    const server = parts.shift();
    const share = parts.shift();
    if (!server || !share || server === '.' || server === '..' || share === '.' || share === '..') {
      throw new Error(`Invalid UNC retrieval path: ${input}`);
    }
    prefix = `//${server}/${share}`;
    remainder = parts.join('/');
  } else if (/^[A-Za-z]:\//.test(path)) {
    prefix = path.slice(0, 2);
    remainder = path.slice(3);
  } else if (path.startsWith('/')) {
    prefix = '/';
    remainder = path.slice(1);
  }

  const segments: string[] = [];
  for (const segment of remainder.split('/')) {
    if (!segment || segment === '.') continue;
    if (segment === '..') {
      if (segments.length === protectedSegments) {
        throw new Error(`Retrieval path escapes its logical root: ${input}`);
      }
      segments.pop();
    } else {
      segments.push(segment);
    }
  }

  const normalized = segments.join('/');
  if (prefix === '/') return normalized ? `/${normalized}` : '/';
  if (prefix.startsWith('//')) return normalized ? `${prefix}/${normalized}` : prefix;
  if (prefix) return normalized ? `${prefix}/${normalized}` : `${prefix}/`;
  if (!normalized) throw new Error('Retrieval paths must not normalize to an empty path.');
  return normalized;
}

function average(values: number[]): number {
  return values.reduce((sum, value) => sum + value, 0) / values.length;
}
