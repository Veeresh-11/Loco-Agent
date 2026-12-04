import { readFileSync } from "node:fs";
import { join } from "node:path";
import { canonicalActionDigest, type CanonicalAction } from "./canonicalActionDigest";

type DigestFixture = {
  vectors: { name: string; action: CanonicalAction; sha256: string }[];
  distinctPairs: { left: string; right: string }[];
};

const fixture = JSON.parse(
  readFileSync(join(__dirname, "../fixtures/canonical-action-digest-v1-edge-cases.json"), "utf8"),
) as DigestFixture;

describe("Canonical action digest v1 shared vectors", () => {
  const digests = new Map<string, string>();

  test.each(fixture.vectors)("$name", async ({ name, action, sha256 }) => {
    const actual = await canonicalActionDigest(action);
    expect(actual).toBe(sha256);
    digests.set(name, actual);
  });

  test.each(fixture.distinctPairs)("$left differs from $right", async ({ left, right }) => {
    const byName = new Map(fixture.vectors.map(vector => [vector.name, vector.action]));
    const leftDigest = await canonicalActionDigest(byName.get(left)!);
    const rightDigest = await canonicalActionDigest(byName.get(right)!);
    expect(leftDigest).not.toBe(rightDigest);
  });
});
