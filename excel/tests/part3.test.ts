import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/frame.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_FRAME_WASM;
assert.ok(path);
const module = await load(await readFile(path));
setEngine(module);
type A = number | number[][];
const bound = functions as unknown as Record<string, (...args: A[]) => number[][]>;
const range = (a: number[]): number[][] => [a];
const zero = (n: number): number[][] => [Array<number>(n).fill(0)];

for (const k of [1, -2]) {
  const q = [
    [k, 2, 3],
    [4, 5, 6],
  ];
  const frame = [
    [2, 1, 1, 1, 0],
    [0, 0],
    [4, 0],
    [0, 1, 200, 3, 4, 0],
    [0, 1, 1, 1, 0, 0, 0],
    [1, 0, k, 0],
  ];
  const truss = [
    [2, 1, 2, 1],
    [0, 0],
    [4, 0],
    [0, 1, 200, 3],
    [0, 1, 1, 0, 0, 0, 0],
    [1, 0, 1, 0, 0, 0, 0],
    [1, k, 0, 0],
  ];
  const cases: [string, A[], number[]][] = [
    ["fef_thermal", [200, 3, 4, 0.01, k, -k, 2], []],
    ["fef_linear", [k, -k, 0, 4, 4], []],
    ["fef_axial_uniform", [k, 4], []],
    ["fef_axial_point", [k, 0, 4], []],
    ["section_forces", [q, k, -k, 4, 2], []],
    ["section_deflection", [q, 200, 4, k, 4, 2], []],
    ["section_forces_point", [q, k, 2, 4, 2], []],
    ["section_forces_linear", [q, k, -k, 1, 3, 4, 4], []],
    ["section_forces_couple", [q, k, 2, 4, 2], []],
    ["section_deflection_point", [q, 200, 4, k, 0, 4, 0], []],
    ["section_deflection_couple", [q, 200, 4, k, 4, 4, 4], []],
    [
      "section_deflection_linear",
      [
        q,
        200,
        4,
        [
          [k, -k],
          [0, 4],
        ],
        4,
        2,
      ],
      [],
    ],
    [
      "frame_solve_p_delta",
      [frame, 50, 1e-8, zero(1), zero(42), zero(6), zero(6)],
      [...frame.flat(), 50, 1e-8],
    ],
    [
      "frame_solve_prescribed",
      [frame, [[k / 100, 0, 0, 0, 0, 0]], zero(42), zero(6), zero(6)],
      [...frame.flat(), k / 100, 0, 0, 0, 0, 0],
    ],
    ["truss_solve", [truss, zero(20), zero(4), zero(4)], truss.flat()],
    ["bar_forces", [truss, [[0, 0, k / 100, 0]], zero(1)], [...truss.flat(), 0, 0, k / 100, 0]],
    [
      "truss_solve_imposed",
      [truss, [[k / 100]], zero(4), zero(20), zero(4), zero(4)],
      [...truss.flat(), 1, k / 100, 0, 0, 0, 0],
    ],
    [
      "bar_forces_imposed",
      [truss, [[k / 100]], [[0, 0, k / 100, 0]], zero(1)],
      [...truss.flat(), 1, k / 100, 0, 0, k / 100, 0],
    ],
  ];
  for (const [name, args, raw] of cases) {
    await test(`Given input ${String(k)}, when ${name} runs, then wrapper bits match`, (): void => {
      const fn = bound[name];
      assert.ok(fn, `missing custom function ${name}`);
      const member = name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase());
      const api = module.f64 as unknown as Record<string, (...a: number[][]) => unknown>;
      const wrapper = api[member];
      assert.ok(wrapper, member);
      const result = wrapper(
        raw.length ? raw : args.flatMap((a): number[] => (typeof a === "number" ? [a] : a.flat())),
      );
      const expected =
        result instanceof Float64Array
          ? [...result]
          : Object.values(result as Record<string, number | Float64Array>).flatMap((v): number[] =>
              typeof v === "number" ? [v] : [...v],
            );
      const actual = fn(...args);
      assert.equal(
        actual[0]?.length,
        result instanceof Float64Array && !name.startsWith("section_") ? 1 : expected.length,
      );
      assert.deepEqual(actual.flat().map(bits), expected.map(bits));
    });
  }
}

await test("Given invalid module inputs, when called, then Excel NUM names the input", (): void => {
  const cases: [string, A[], RegExp][] = [
    ["frame_solve_p_delta", [range([0, 0, 0, 0, 0]), 0.5, 1e-8, [], [], [], []], /#NUM!.*max_iter/],
    ["fef_thermal", [0, 1, 1, 0, 0, 0, 1], /#NUM!.*e/],
    ["truss_solve", [range([0, 0, 0, 0]), [], [[0]], []], /#NUM!.*disp/],
    ["fef_linear", [1, 2, 2, 1, 4], /#NUM!.*b/],
    ["section_forces", [zero(6), 0, 0, 4, 5], /#NUM!.*x/],
  ];
  for (const [name, args, error] of cases) {
    const fn = bound[name];
    assert.ok(fn, name);
    assert.throws((): unknown => fn(...args), error);
  }
});
