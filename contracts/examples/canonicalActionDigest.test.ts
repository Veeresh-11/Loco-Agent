import { readFileSync } from "node:fs";
import { join } from "node:path";
import { canonicalActionBytes, canonicalActionDigest, type CanonicalAction } from "./canonicalActionDigest";

type DigestFixture = {
  vectors: { name: string; action: CanonicalAction; sha256: string }[];
  distinctPairs: { left: string; right: string }[];
};

const fixture = JSON.parse(
  readFileSync(join(__dirname, "../fixtures/canonical-action-digest-v1-edge-cases.json"), "utf8"),
) as DigestFixture;

describe("Canonical action digest v1 shared vectors", () => {
  test.each(fixture.vectors)("$name", async ({ action, sha256 }) => {
    const actual = await canonicalActionDigest(action);
    expect(actual).toBe(sha256);
  });

  test.each(fixture.distinctPairs)("$left differs from $right", async ({ left, right }) => {
    const byName = new Map(fixture.vectors.map(vector => [vector.name, vector.action]));
    const leftDigest = await canonicalActionDigest(byName.get(left)!);
    const rightDigest = await canonicalActionDigest(byName.get(right)!);
    expect(leftDigest).not.toBe(rightDigest);
  });
});

describe("Canonical action digest v1 u64 input domain", () => {
  const read = (max_bytes: number | bigint) => ({ type: "read_file" as const, path: "x", max_bytes });
  test("accepts zero and the full u64 maximum via bigint", async () => {
    expect(await canonicalActionDigest(read(0))).toMatch(/^[0-9a-f]{64}$/);
    expect(await canonicalActionDigest(read(0xffffffffffffffffn))).toMatch(/^[0-9a-f]{64}$/);
  });
  test.each([-1, Number.MAX_SAFE_INTEGER + 1, 2 ** 64])("rejects invalid number input %s", value => {
    expect(() => canonicalActionBytes(read(value))).toThrow(RangeError);
  });
  test.each([-1n, 0x10000000000000000n])("rejects out-of-range bigint input %s", value => {
    expect(() => canonicalActionBytes(read(value))).toThrow(RangeError);
  });
  test("applies the same validation to command timeout", () => {
    expect(() => canonicalActionBytes({ type: "run_command", executable: "x", args: [], timeout_ms: -1 })).toThrow(RangeError);
  });
});
  test("rejects unpaired UTF-16 surrogates before UTF-8 encoding", () => {
    expect(() => canonicalActionBytes(read(String.fromCharCode(0xd800)))).toThrow(RangeError);
    expect(() => canonicalActionBytes(read(String.fromCharCode(0xdc00)))).toThrow(RangeError);
    expect(() => canonicalActionBytes(read("😀"))).not.toThrow();
  });
});
