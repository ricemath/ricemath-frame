import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { test } from "node:test";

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
  assert.ok(data.functions.some((f): boolean => f.parameters.some((p): boolean => p.dimensionality === "matrix")));
  const register = read(resolve(root, "excel/src/register.ts"));
  const ids = [...register.matchAll(/^  ([A-Z_]+): functions\.([a-z_]+),$/gm)];
  assert.deepEqual(ids.map((m): string | undefined => m[1]).sort(), data.functions.map((f): string => f.id).sort());
  for (const id of ids) assert.equal(id[1]?.toLowerCase(), id[2]);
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
for (const [before, after] of [["The local stiffness of a plane frame element.", ""], ["@param e Elastic modulus (kN/m²), finite and positive.", "@param e"]]) {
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
for (const [before, after] of [['DefaultValue="FRAME"', 'DefaultValue="WRONG"'], ["/excel/src/functions.html", "/missing.html"], ["</Hosts>", "</Wrong>"], ["0.1.0.0", "9.0.0.0"]]) {
  await test(`Given invalid manifest ${after}, when checked, then rejected`, (): void => {
    const dir = sandbox();
    const path = resolve(dir, "excel/manifest.xml");
    writeFileSync(path, read(path).replaceAll(before, after));
    assert.notEqual(run(dir, "check-manifest").status, 0);
  });
}
