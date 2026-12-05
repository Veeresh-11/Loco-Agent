"use strict";

const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawnSync } = require("node:child_process");

const scanner = path.resolve(__dirname, "../check-privileged-operations.js");

function fixture(source, entries = []) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), "loco-op-scan-"));
  fs.mkdirSync(path.join(root, "src"), { recursive: true });
  fs.mkdirSync(path.join(root, "docs/security"), { recursive: true });
  fs.writeFileSync(path.join(root, "docs/security/TYPESCRIPT_PRIVILEGED_OPERATION_INVENTORY.md"), "reviewed");
  fs.writeFileSync(path.join(root, "src/fixture.ts"), source);
  const baseline = path.join(root, "baseline.json");
  fs.writeFileSync(baseline, JSON.stringify({ version: 1, entries }));
  return { root, baseline };
}

function run(f) {
  return spawnSync(process.execPath, [scanner], {
    encoding: "utf8",
    env: {
      ...process.env,
      LOCO_OPERATION_SCAN_ROOT: f.root,
      LOCO_OPERATION_BASELINE_PATH: f.baseline
    }
  });
}

afterEach(() => {
  // Fixtures are created under the OS temp directory and removed by the test owner.
});

test("accepts an exact reviewed import and direct-call baseline", () => {
  const f = fixture(
    'import * as cp from "child_process";\n' +
    'cp.spawn("tool", [], { shell: false });\n' +
    'import * as vscode from "vscode";\n' +
    'vscode.workspace.fs.readFile(uri);\n',
    [
      { file: "src/fixture.ts", kind: "import", operation: "child_process", count: 1, reason: "Reviewed fixture import." },
      { file: "src/fixture.ts", kind: "call", operation: "cp.spawn", count: 1, reason: "Reviewed fixture process call." },
      { file: "src/fixture.ts", kind: "call", operation: "vscode.workspace.fs.readFile", count: 1, reason: "Reviewed fixture workspace read." }
    ]
  );
  const result = run(f);
  expect(result.status).toBe(0);
  fs.rmSync(f.root, { recursive: true, force: true });
});

test("rejects a newly introduced privileged API group", () => {
  const f = fixture('import * as vscode from "vscode"; vscode.workspace.fs.unlink(uri);');
  const result = run(f);
  expect(result.status).toBe(1);
  expect(result.stderr).toContain("Unreviewed privileged operation");
  fs.rmSync(f.root, { recursive: true, force: true });
});

test("rejects an increased occurrence count", () => {
  const f = fixture(
    'import * as vscode from "vscode"; vscode.workspace.fs.readFile(a); vscode.workspace.fs.readFile(b);',
    [{ file: "src/fixture.ts", kind: "call", operation: "vscode.workspace.fs.readFile", count: 1, reason: "One reviewed read." }]
  );
  const result = run(f);
  expect(result.status).toBe(1);
  expect(result.stderr).toContain("count changed");
  fs.rmSync(f.root, { recursive: true, force: true });
});

test("rejects stale baseline entries", () => {
  const f = fixture("export const harmless = true;", [
    { file: "src/fixture.ts", kind: "call", operation: "vscode.workspace.fs.readFile", count: 1, reason: "Removed call." }
  ]);
  const result = run(f);
  expect(result.status).toBe(1);
  expect(result.stderr).toContain("Stale baseline entry");
  fs.rmSync(f.root, { recursive: true, force: true });
});

test("rejects malformed baseline entries", () => {
  const f = fixture("export const harmless = true;");
  fs.writeFileSync(f.baseline, JSON.stringify({ version: 1, entries: [{ file: "src/fixture.ts", kind: "call", operation: "x", count: 1 }] }));
  const result = run(f);
  expect(result.status).toBe(1);
  expect(result.stderr).toContain("Invalid baseline entry");
  fs.rmSync(f.root, { recursive: true, force: true });
});

test("does not count API names in comments or string literals", () => {
  const f = fixture(
    '// vscode.workspace.fs.unlink(uri);\n' +
    'const example = "child_process spawn vscode.workspace.fs.writeFile";\n' +
    'export const harmless = true;'
  );
  const result = run(f);
  expect(result.status).toBe(0);
  fs.rmSync(f.root, { recursive: true, force: true });
});
