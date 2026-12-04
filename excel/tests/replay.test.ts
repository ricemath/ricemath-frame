import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/frame.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, records, fixtureRows } from "./lib/fixtures.ts";

const results = process.env.RICEMATH_FRAME_RESULTS;
assert.ok(results, "RICEMATH_FRAME_RESULTS must name the native results file");
const wasm = process.env.RICEMATH_FRAME_WASM;
assert.ok(wasm, "RICEMATH_FRAME_WASM must name the wasm target");
const module = await load(await readFile(wasm));
setEngine(module);
type Argument = number | number[][];
type Bound = (...args: Argument[]) => number | boolean | number[][];
const bound = functions as unknown as Record<string, Bound>;
const range = (a: number[]): number[][] => a.map((v): number[] => [v]);
function argumentsFor(name: string, a: number[]): Argument[] {
  const at = (i: number): number => {
    const value = a[i];
    assert.ok(value !== undefined);
    return value;
  };
  const layouts: Record<string, number[]> = {
    frame_global_stiffness: [0, 0, 0, 2, 2],
    truss_global_stiffness: [0, 0, 2, 2],
    frame_global_geometric_stiffness: [0, 2, 2],
    local_load: [0, 0, 2, 2],
    projected_load: [0, 2, 2],
    timoshenko_global_stiffness: [0, 0, 0, 0, 0, 2, 2],
    released_fixed_end: [0, 6, 0],
    spring_fixed_end: [0, 0, 0, 0, 0, 6],
  };
  let pos = 0;
  const layout = layouts[name];
  if (layout)
    return layout.map((width): Argument => {
      const start = pos;
      pos += width || 1;
      return width ? [a.slice(start, pos)] : at(start);
    });
  switch (name) {
    case "ldlt_solve":
      return [range(a.slice(1, 1 + at(0))), range(a.slice(1 + at(0)))];
    case "check_slices":
      return [
        at(0),
        range(a.slice(3, 3 + at(1))),
        range(a.slice(3 + at(1), 3 + at(1) + at(2))),
        range(a.slice(3 + at(1) + at(2))),
      ];
    case "frame_solve":
    case "frame_solve_with_axial":
    case "member_end_forces": {
      const end = 5 + 2 * at(0) + 6 * at(1) + 7 * at(2) + 4 * at(3) + 7 * at(4);
      const n = 3 * at(0);
      const model = range(a.slice(0, end));
      if (name === "member_end_forces")
        return [model, range(a.slice(end)), range(Array<number>(6 * at(1)).fill(0))];
      const buffers = [
        range(Array<number>(n * (n + 1)).fill(0)),
        range(Array<number>(n).fill(0)),
        range(Array<number>(n).fill(0)),
      ];
      return name === "frame_solve"
        ? [model, ...buffers]
        : [model, range(a.slice(end)), ...buffers];
    }
    default:
      return a;
  }
}

await test("Given native records, when bound functions run, then bits and Excel errors match", async (): Promise<void> => {
  assert.equal(typeof bound.fef_uniform, "function", "part 2 functions must exist");
  const counts = new Map<string, number>();
  let replayed = 0;
  const rows = await records(results);
  for (const row of rows) {
    const name = module.functionNames[row.fn];
    assert.ok(name);
    const fn = bound[name];
    if (!fn) {
      counts.set(name, (counts.get(name) ?? 0) + 1);
      continue;
    }
    const args = argumentsFor(name, row.args);
    if (row.status) {
      const kind = row.status % 256;
      const code = kind === 1 || kind === 3 ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): unknown => fn(...args),
        (error: unknown): boolean => error instanceof Error && error.message.startsWith(code),
        row.id,
      );
    } else {
      const value = fn(...args);
      const actual =
        typeof value === "number"
          ? [bits(value)]
          : typeof value === "boolean"
            ? []
            : value.flat().map(bits);
      const expected = row.out.map(bits);
      assert.deepEqual(actual, expected, `${name}: ${row.id}`);
    }
    replayed++;
  }
  assert.ok(replayed > 0);
  assert.equal((await fixtureRows(results)).length, rows.length - 3);
  console.log(
    `Excel replayed ${String(replayed)} f64 R lines; unbound: ${JSON.stringify(Object.fromEntries(counts))}`,
  );
});

await test("Given integer and buffer edge cases, when called, then Excel errors or TRUE result", (): void => {
  for (const n of [-1, 0.5, Infinity, NaN, 65536])
    assert.throws((): unknown => functions.work_len(n), /#NUM!.*n/);
  for (const r of [-1, 0.5, Infinity, NaN, 4])
    assert.throws(
      (): unknown => functions.released_local_stiffness(1, 1, 1, 1, r),
      /#NUM!.*release/,
    );
  assert.equal(functions.check_slices(0, [], [], []), true);
  assert.throws((): unknown => functions.check_slices(1, [], [[0]], [[0]]), /#NUM!.*work/);
  assert.deepEqual(functions.local_load(2, 3, [[0], [0]], [[1, 0]]), [[2], [3]]);
});
