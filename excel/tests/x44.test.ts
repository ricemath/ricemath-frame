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
const col = (values: number[]): number[][] => values.map((v): number[] => [v]);
const chain = [2, -1, 0, -1, 2, -1, 0, -1, 2];
const same = (actual: number[][], expected: ArrayLike<number>): void => {
  assert.deepEqual(actual.flat().map(bits), Array.from(expected, bits));
};

await test("Given a support angle, when INCLINED_ROTATION runs, then bits match the wasm wrapper", (): void => {
  same(functions.inclined_rotation(0.6, 0.8), module.f64.inclinedRotation(0.6, 0.8));
});
await test("Given a dense system, when INCLINED_RESTRAIN and INCLINED_RESTORE run, then bits match", (): void => {
  const k = [4, 1, 0, 1, 5, 2, 0, 2, 6];
  const f = [1, 2, 3];
  same(
    functions.inclined_restrain([k], col(f), 0, 0.6, 0.8),
    module.f64.inclinedRestrain(3, 0, 0.6, 0.8, k, f),
  );
  same(functions.inclined_restore(col(f), 0, 0.6, 0.8), module.f64.inclinedRestore(0, 0.6, 0.8, f));
});
await test("Given a tridiagonal chain, when the band functions run, then x_i = i (n + 1 - i) / 2", (): void => {
  const n = 5;
  const dense = Array.from({ length: n * n }, (_, p): number => {
    const [i, j] = [Math.floor(p / n), p % n];
    return i === j ? 2 : Math.abs(i - j) === 1 ? -1 : 0;
  });
  const width = functions.half_bandwidth([dense], n);
  assert.deepEqual(width, [[1]]);
  const band = functions.band_from_dense([dense], n, 1);
  same(band, module.f64.bandFromDense(n, 1, dense));
  const x = functions.band_ldlt_solve(band, 1, col(Array<number>(n).fill(1)));
  same(x, module.f64.bandLdltSolve(1, n, band.flat(), Array<number>(n).fill(1)));
  x.flat().forEach((v, p): void => {
    assert.ok(Math.abs(v - ((p + 1) * (n - p)) / 2) < 1e-12);
  });
});
await test("Given the documented example, when BAND_LDLT_SOLVE runs, then x is 1.5, 2, 1.5", (): void => {
  const band = functions.band_from_dense([chain], 3, 1);
  assert.deepEqual(band.flat(), [2, 0, 2, -1, 2, -1]);
  assert.deepEqual(functions.band_ldlt_solve(band, 1, col([1, 1, 1])).flat(), [1.5, 2, 1.5]);
});
await test("Given invalid inputs, when called, then Excel NUM names the input", (): void => {
  assert.throws((): unknown => functions.inclined_restore(col([1, 2]), 5, 1, 0), /#NUM!/);
  assert.throws((): unknown => functions.half_bandwidth([chain], 2), /#NUM!/);
});
