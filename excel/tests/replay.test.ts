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
  const point = (at: number): number[][] => [a.slice(at, at + 2)];
  switch (name) {
    case "frame_global_stiffness":
      return [...a.slice(0, 3), point(3), point(5)];
    case "truss_global_stiffness":
      return [...a.slice(0, 2), point(2), point(4)];
    case "frame_global_geometric_stiffness":
      return [at(0), point(1), point(3)];
    case "local_load":
      return [...a.slice(0, 2), point(2), point(4)];
    case "projected_load":
      return [at(0), point(1), point(3)];
    case "timoshenko_global_stiffness":
      return [...a.slice(0, 5), point(5), point(7)];
    case "released_fixed_end":
      return [at(0), range(a.slice(1, 7)), at(7)];
    case "spring_fixed_end":
      return [...a.slice(0, 5), range(a.slice(5))];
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
