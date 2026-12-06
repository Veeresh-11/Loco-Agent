/** Canonical LOCO action digest v1 helper. See contracts/action-digest-v1.md */
const PREFIX = new TextEncoder().encode("LOCO-ACTION-DIGEST-V1\0");
const encoder = new TextEncoder();

function join(...parts: Uint8Array[]): Uint8Array {
  const size = parts.reduce((n, p) => n + p.length, 0);
  const out = new Uint8Array(size);
  let offset = 0;
  for (const part of parts) { out.set(part, offset); offset += part.length; }
  return out;
}

/** Accept safe JS numbers or bigint for the complete unsigned 64-bit domain. */
function u64(value: number | bigint): Uint8Array {
  let integer: bigint;
  if (typeof value === "number") {
    if (!Number.isSafeInteger(value) || value < 0) {
      throw new RangeError("u64 number must be a safe nonnegative integer; use bigint for larger values");
    }
    integer = BigInt(value);
  } else {
    integer = value;
  }
  if (integer < 0n || integer > 0xffffffffffffffffn) {
    throw new RangeError("u64 out of range");
  }
  const out = new Uint8Array(8);
  new DataView(out.buffer).setBigUint64(0, integer, false);
  return out;
}
function assertWellFormedUnicode(value: string): void {
  for (let index = 0; index < value.length; index += 1) {
    const unit = value.charCodeAt(index);
    if (unit >= 0xd800 && unit <= 0xdbff) {
      const next = value.charCodeAt(index + 1);
      if (!(next >= 0xdc00 && next <= 0xdfff)) {
        throw new RangeError("string contains an unpaired UTF-16 surrogate");
      }
      index += 1;
    } else if (unit >= 0xdc00 && unit <= 0xdfff) {
      throw new RangeError("string contains an unpaired UTF-16 surrogate");
    }
  }
}

function stringBytes(value: string): Uint8Array {
  // TextEncoder replaces lone surrogates with U+FFFD. Reject them instead so
  // TypeScript accepts the same Unicode scalar strings as Python and Rust.
  assertWellFormedUnicode(value);
  const bytes = encoder.encode(value);
  return join(u64(bytes.length), bytes);
}
function optionalString(value?: string | null): Uint8Array {
  return value == null ? Uint8Array.of(0) : join(Uint8Array.of(1), stringBytes(value));
}
function optionalU64(value?: number | bigint | null): Uint8Array {
  return value == null ? Uint8Array.of(0) : join(Uint8Array.of(1), u64(value));
}

export type CanonicalAction =
  | { type: "read_file"; path: string; max_bytes?: number | bigint | null }
  | { type: "propose_patch"; path: string; patch: string; expected_target_sha256?: string | null }
  | { type: "run_command"; executable: string; args: string[]; working_directory?: string | null; timeout_ms?: number | bigint | null };

export function canonicalActionBytes(action: CanonicalAction): Uint8Array {
  let body: Uint8Array;
  switch (action.type) {
    case "read_file":
      body = join(Uint8Array.of(1), stringBytes(action.path), optionalU64(action.max_bytes));
      break;
    case "propose_patch":
      body = join(Uint8Array.of(2), stringBytes(action.path), stringBytes(action.patch), optionalString(action.expected_target_sha256));
      break;
    case "run_command":
      body = join(Uint8Array.of(3), stringBytes(action.executable), u64(action.args.length),
        ...action.args.map(stringBytes), optionalString(action.working_directory), optionalU64(action.timeout_ms));
      break;
    default: {
      const unreachable: never = action;
      throw new Error(`Unsupported action: ${unreachable}`);
    }
  }
  return join(PREFIX, body);
}

export async function canonicalActionDigest(action: CanonicalAction): Promise<string> {
  const hash = await crypto.subtle.digest("SHA-256", canonicalActionBytes(action));
  return Array.from(new Uint8Array(hash), b => b.toString(16).padStart(2, "0")).join("");
}
