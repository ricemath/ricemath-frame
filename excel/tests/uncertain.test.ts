import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";
import { load } from "../../wasm/js/frame.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as uncertain from "../src/functions_u.ts";

const root = resolve(import.meta.dirname, "../..");
const path = process.env.RICEMATH_FRAME_WASM;
assert.ok(path, "RICEMATH_FRAME_WASM must name the wasm target");
setEngine(await load(await readFile(path)));
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
type Cells = (number | string)[][];
type Row = [number, number, number];
type Udf = (...args: number[]) => Cells;
type Plain = (...args: number[]) => number[][];
const udf = uncertain as unknown as Record<string, Udf>;
const base = plain as unknown as Record<string, Plain>;

async function reference(): Promise<Map<string, { x: number[]; rows: Row[] }>> {
  const groups = new Map<string, { x: number[]; rows: Row[] }>();
  for (const line of (
    await readFile(resolve(root, "tests/data/uncertain_reference.tsv"), "utf8")
  ).split("\n")) {
    if (line === "" || line.startsWith("#")) continue;
    const f = line.split("\t");
    const key = `${f[0] ?? ""}\t${f[1] ?? ""}`;
    const group = groups.get(key) ?? { x: (f[1] ?? "").split(",").map(Number), rows: [] };
    group.rows.push([Number(f[2]), Number(f[3]), Number(f[4])]);
    groups.set(key, group);
  }
  return groups;
}

await test("Given the reference table, when the _U functions run, then value and std_dev agree", async (): Promise<void> => {
  let checked = 0;
  for (const [key, group] of await reference()) {
    const name = key.split("\t")[0] ?? "";
    const u = group.x.map((v) => Math.abs(v) * 1e-6);
    const cells = udf[`${name}_u`]?.(...group.x, ...u);
    const want = base[name]?.(...group.x);
    assert.ok(cells !== undefined && want !== undefined, name);
    assert.equal(cells.length, want.length, name);
    cells.forEach((row, k): void => {
      assert.equal(row.length, 3);
      assert.ok(Object.is(row[0], want[k]?.[0]), `${name}: value bits of output ${String(k)}`);
      const variance = group.rows
        .filter((r) => r[0] === k)
        .reduce((sum, r) => sum + (r[2] * (u[r[1]] ?? 0)) ** 2, 0);
      const got = Number(row[1]);
      const expect = Math.sqrt(variance);
      assert.ok(
        Math.abs(got - expect) <= 1e-9 * expect,
        `${name} output ${String(k)}: ${String(got)} vs ${String(expect)}`,
      );
      assert.equal(row[2], "");
    });
    checked += 1;
  }
  assert.ok(checked >= 16);
});

await test("Given empty standard deviation cells, when run, then the std_dev is 0", (): void => {
  const cells = udf["fef_uniform_u"]?.(
    -10,
    4,
    undefined as unknown as number,
    null as unknown as number,
  );
  assert.ok(cells);
  assert.ok(cells.every((row) => row[1] === 0));
});

await test("Given a bad std_dev, when run, then the error names std_dev", (): void => {
  assert.throws(() => udf["fef_uniform_u"]?.(-10, 4, -1, 0), /#NUM!.*std_dev/);
  assert.throws(() => udf["fef_uniform_u"]?.(-10, 4, Number.NaN, 0), /std_dev/);
});

await test("Given a range edge within 2 std_dev, when run, then the note has near_limit", (): void => {
  const cells = udf["fef_uniform_u"]?.(-10, 4, 0, 3);
  assert.ok(cells?.every((row) => String(row[2]).startsWith("near_limit")));
});

await test("Given the release code, when it is bad, then the call is refused", (): void => {
  assert.throws(() => udf["released_local_stiffness_u"]?.(200, 1, 2, 4, 9, 0, 0, 0, 0));
  assert.equal(udf["released_local_stiffness_u"]?.(200, 1, 2, 4, 1, 0, 0, 0, 0).length, 36);
});

await test("Given the plain functions, when listed, then each _U function has its plain name", (): void => {
  for (const name of Object.keys(udf))
    assert.ok(name.endsWith("_u") && name.slice(0, -2) in base, name);
});
