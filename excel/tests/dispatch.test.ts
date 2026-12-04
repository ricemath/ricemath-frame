import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { FrameError, load, STATUS } from '../../wasm/js/frame.js';
import { call, engine, setEngine, setErrorFactory } from '../src/engine.ts';
import {
  frame_local_stiffness,
  frame_global_stiffness,
  truss_global_stiffness,
  frame_local_geometric_stiffness,
} from '../src/functions.ts';

await test('Given no engine, when read, then initialization is required', (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env.RICEMATH_FRAME_WASM;
assert.ok(path, 'RICEMATH_FRAME_WASM must name the wasm target');
const module = await load(await readFile(path));
setEngine(module);

await test('Given wasm, when stiffness functions run, then every result bit matches', (): void => {
  const start = [[1, 2]];
  const end = [[4], [6]];
  const pairs = [
    [frame_local_stiffness(200, 3, 4, 5), module.f64.frameLocalStiffness(200, 3, 4, 5)],
    [frame_global_stiffness(200, 3, 4, start, end), module.f64.frameGlobalStiffness(200, 3, 4, [1, 2], [4, 6])],
    [truss_global_stiffness(200, 3, start, end), module.f64.trussGlobalStiffness(200, 3, [1, 2], [4, 6])],
    [frame_local_geometric_stiffness(-10, 5), module.f64.frameLocalGeometricStiffness(-10, 5)],
  ] as const;
  for (const [actual, expected] of pairs) {
    const values = new Float64Array(actual.flat());
    assert.deepEqual(new Uint8Array(values.buffer), new Uint8Array(expected.buffer));
    assert.equal(actual.length, expected.length);
    assert.ok(actual.every((row: number[]): boolean => row.length === 1));
  }
});

await test('Given invalid input, when dispatched, then NUM names the input', (): void => {
  assert.throws((): unknown => frame_local_stiffness(0, 3, 4, 5), /#NUM!.*e/);
  assert.throws((): unknown => truss_global_stiffness(200, 3, [[0, 0]], [[0, 0]]), /#NUM!.*end/);
});

await test('Given FrameError kinds, when caught, then the error factory receives Excel codes', (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const [status, code] of [[STATUS.INVALID_INPUT, '#NUM!'], [STATUS.NO_VALUE, '#NUM!'], [STATUS.UNSTABLE, '#VALUE!'], [STATUS.BAD_CALL, '#VALUE!']] as const) {
    assert.throws((): unknown => call((): never => { throw new FrameError(status + 256, 'kind', 'input', 'reason'); }), new RegExp(`${code.replace(/[!*]/g, '\\$&')}.*input`));
  }
  const original = new Error('original');
  assert.throws((): unknown => call((): never => { throw original; }), (error: unknown): boolean => error === original);
  assert.equal(call((): number => 7), 7);
});
