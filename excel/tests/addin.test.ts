import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const root = resolve(import.meta.dirname, "../..");
const read = (path: string): string => readFileSync(path, "utf8");
function sandbox(): string {
  mkdirSync(resolve(root, "target"), { recursive: true });
  const dir = mkdtempSync(resolve(root, "target/addin-test-"));
  cpSync(resolve(root, "excel"), resolve(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [resolve(dir, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
  });
}
await test("Given JSDoc, when checked, then 41 generated functions match", (): void => {
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const data = JSON.parse(read(resolve(root, "excel/generated/functions.json"))) as {
    functions: { id: string; parameters: { type: string; dimensionality: string }[] }[];
  };
  assert.equal(data.functions.length, 41);
  assert.ok(
    data.functions.some((f): boolean =>
      f.parameters.some((p): boolean => p.dimensionality === "matrix"),
    ),
  );
});
await test("Given changed param text, when checked, then the function and first line are named without writing", (): void => {
  const dir = sandbox();
  const path = resolve(dir, "excel/src/functions.ts");
  writeFileSync(path, read(path).replace("@param e Elastic", "@param e Changed elastic"));
  const generated = resolve(dir, "excel/generated/functions.json");
  const before = read(generated);
  const result = run(dir, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /FRAME_LOCAL_STIFFNESS.*line \d+/);
  assert.equal(read(generated), before);
});
for (const [before, after] of [
  ["The local stiffness of a plane frame element.", ""],
  ["@param e Elastic modulus (kN/m²), finite and positive.", "@param e"],
] as const) {
  await test(`Given missing documentation ${before}, when generated, then the function is named`, (): void => {
    const dir = sandbox();
    const path = resolve(dir, "excel/src/functions.ts");
    writeFileSync(path, read(path).replace(before, after));
    assert.match(String(run(dir, "functions-json").stderr), /FRAME_LOCAL_STIFFNESS/);
  });
}
await test("Given the manifest, when validated, then namespace and resources pass", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
});
for (const [before, after] of [
  ['DefaultValue="FRAME"', 'DefaultValue="WRONG"'],
  ["/excel/src/functions.html", "/missing.html"],
  ["</Hosts>", "</Wrong>"],
  ["0.1.0.0", "9.0.0.0"],
  ["<Permissions>", "<1Invalid /><Permissions>"],
  ["<!-- localhost", "<!-- invalid -- localhost"],
] as const) {
  await test(`Given invalid manifest ${after}, when checked, then rejected`, (): void => {
    const dir = sandbox();
    const path = resolve(dir, "excel/manifest.xml");
    writeFileSync(path, read(path).replaceAll(before, after));
    assert.notEqual(run(dir, "check-manifest").status, 0);
    assert.notEqual(run(dir, "build", resolve(dir, "dist")).status, 0);
  });
}
await test("Given a build, when Office starts, then engine and all associations load with Excel errors", (): void => {
  const dir = sandbox();
  cpSync(resolve(root, "wasm/js"), resolve(dir, "wasm/js"), { recursive: true });
  const out = resolve(dir, "dist");
  const result = run(dir, "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  assert.match(String(result.stdout), /SKIPPED: wasm module is not built/);
  mkdirSync(resolve(dir, "target/wasm"), { recursive: true });
  const wasm = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]);
  writeFileSync(resolve(dir, "target/wasm/ricemath_frame_wasm.wasm"), wasm);
  assert.equal(run(dir, "build", out).status, 0);
  assert.deepEqual(
    new Uint8Array(readFileSync(resolve(out, "excel/src/ricemath_frame_wasm.wasm"))),
    wasm,
  );
  for (const file of [
    "excel/src/register.js",
    "excel/src/engine.js",
    "excel/src/functions.js",
    "wasm/js/frame.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    assert.ok(read(resolve(out, file)).length, file);
  }
  writeFileSync(
    resolve(out, "wasm/js/frame.js"),
    `
    export const STATUS = { INVALID_INPUT: 1, NO_VALUE: 3 };
    export class FrameError extends Error { constructor() { super(); this.status = 1; } }
    export async function load(bytes) {
      if (bytes.byteLength !== 3) throw Error('wrong module');
      return { f64: { workLen: () => [7] } };
    }
  `,
  );
  const check = spawnSync(
    process.execPath,
    [
      "--input-type=module",
      "-e",
      `
    import assert from 'node:assert/strict';
    let ready; const registered = new Map();
    globalThis.Office = { onReady: (fn) => { ready = fn; } };
    globalThis.CustomFunctions = {
      associate: (id, fn) => registered.set(id, fn),
      Error: class extends Error { constructor(code, message) { super(code + ": " + message); } },
      ErrorCode: { invalidNumber: 'NUM', notAvailable: 'NA', invalidValue: 'VALUE' }
    };
    globalThis.fetch = async (url) => {
      assert.equal(url.pathname.endsWith('/excel/src/ricemath_frame_wasm.wasm'), true);
      return { ok: true, arrayBuffer: async () => new ArrayBuffer(3) };
    };
    await import(${JSON.stringify(pathToFileURL(resolve(out, "excel/src/register.js")).href)});
    assert.equal(registered.size, 0); await ready();
    const metadata = ${read(resolve(out, "excel/generated/functions.json"))};
    assert.deepEqual([...registered.keys()].sort(), metadata.functions.map((f) => f.id).sort());
    assert.equal(registered.get('WORK_LEN')(1), 7);
    const { call } = await import(${JSON.stringify(pathToFileURL(resolve(out, "excel/src/engine.js")).href)});
    const { FrameError } = await import(${JSON.stringify(pathToFileURL(resolve(out, "wasm/js/frame.js")).href)});
    for (const [status, code] of [[1, 'NUM'], [3, 'NUM'], [4, 'VALUE']]) {
      assert.throws(() => call(() => { const error = new FrameError(); error.status = status; throw error; }), new RegExp(code));
    }
  `,
    ],
    { encoding: "utf8" },
  );
  assert.equal(check.status, 0, check.stderr);
});
