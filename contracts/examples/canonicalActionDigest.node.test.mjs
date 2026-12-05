import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import { canonicalActionDigest } from "./canonicalActionDigest.ts";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(await readFile(join(here, "../fixtures/canonical-action-digest-v1-edge-cases.json"), "utf8"));

test("canonical action digest v1 shared edge-case vectors", async () => {
  const digests = new Map();
  for (const vector of fixture.vectors) {
    const actual = await canonicalActionDigest(vector.action);
    assert.equal(actual, vector.sha256, vector.name);
    digests.set(vector.name, actual);
  }
  for (const pair of fixture.distinctPairs) {
    assert.notEqual(digests.get(pair.left), digests.get(pair.right), `${pair.left} vs ${pair.right}`);
  }
});
