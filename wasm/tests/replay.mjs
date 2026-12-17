// Given native bit records, every fixture call must give equal WebAssembly bits and error fields.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { FrameError, load } from '../js/frame.js';

const module = await WebAssembly.compile(await readFile(process.argv[3] ?? 'target/wasm/ricemath_frame_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module has no imports');
const m = await load(module);
const view = new DataView(new ArrayBuffer(8));
const number = (hex) => { assert.match(hex, /^[\da-f]{16}$/); view.setBigUint64(0, BigInt(`0x${hex}`)); return view.getFloat64(0); };
const bits = (v) => { view.setFloat64(0, v); return view.getBigUint64(0).toString(16).padStart(16, '0'); };
const encode = (values) => Array.from(values, bits).join(',') || '-';
const seen = new Set();
let count = 0, differences = 0, end;
const differ = (message) => { if (differences++ < 20) console.error(message); };
for (const line of (await readFile(process.argv[2] ?? 'target/wasm/fixture_results.tsv', 'utf8')).trimEnd().split('\n')) {
  if (line.startsWith('END ')) { assert.equal(end, undefined); end = Number(line.slice(4)); continue; }
  assert.equal(end, undefined, 'END must be last');
  const [tag, type, fn, id, args, want, status, field, ...extra] = line.split('\t');
  assert.equal(tag, 'R'); assert.equal(extra.length, 0); assert.ok(['f64', 'f32'].includes(type));
  const name = m.functionNames[Number(fn)];
  assert.ok(name, `unknown function ${fn}`);
  seen.add(`${type}:${fn}`); count++;
  let got = '-', code = 0, input = '-';
  try { got = encode(m[type].call(name, args === '-' ? [] : args.split(',').map(number))); }
  catch (error) {
    if (!(error instanceof FrameError)) throw error;
    code = error.status; input = error.input || '-';
  }
  if (code !== Number(status) || got !== want || input !== field) differ(`${type} ${fn} ${id}: status ${code}/${status}, field ${input}/${field}, bits ${got}/${want}`);
}
if (count !== end) differ(`count ${count} differs from END ${end}`);
for (let fn = 0; fn < m.functionNames.length; fn++) {
  if ([19, 20].includes(fn)) continue; // These two function numbers are reserved, with no implementation.
  if (fn >= 43 && fn <= 53) continue; // The 3-D, inclined and band functions are checked against Rust by the Rust tests and by the checks below.
  for (const type of ['f64', 'f32']) if (!seen.has(`${type}:${fn}`)) differ(`missing ${type} function ${fn}`);
}
for (const type of ['f64', 'f32']) {
  const api = m[type];
  for (const [member, name, args] of [
    ['fefUniform', 'fef_uniform', [3, 4]],
    ['frameLocalStiffness', 'frame_local_stiffness', [8, 2, 1, 4]],
    ['sectionForcesPoint', 'section_forces_point', [[2, 4, 3, 1, -2, 0.5], 3, 1, 4, 2]],
  ]) assert.equal(encode(api[member](...args)), encode(api.call(name, args)), member);
}
for (const type of ['f64', 'f32']) {
  const api = m[type];
  const section = [2e8, 8e7, 0.004, 1e-5, 2e-5, 3e-6, 3];
  assert.equal(api.frame3dLocalStiffness(...section).length, 144);
  assert.equal(encode(api.frame3dLocalStiffness(...section)), encode(api.call('frame3d_local_stiffness', section)));
  assert.deepEqual([...api.frame3dRotation(0, 0, 0, 2, 0, 0, 0, 1, 0)], [1, 0, 0, 0, 1, 0, 0, 0, 1]);
  const amplified = 2 / (1 - 100 / 400);
  assert.equal(api.frame3dAmplifyPDeltaAf(2, 100, 400)[0], type === 'f64' ? amplified : Math.fround(amplified));
  assert.deepEqual([...api.frame3dCombine(2, 2, [2, -1], [1, 2, 3, 5])], [-1, -1]);
  assert.throws(() => api.frame3dLocalStiffness(2e8, 8e7, 0.004, 1e-5, 2e-5, 3e-6, 0), (e) => e.name === 'FrameError');
}
for (const type of ['f64', 'f32']) {
  const api = m[type];
  // The values are those of the Rust doc examples; wasm/src tests compare the bits with Rust.
  const near = (got, want) => {
    assert.equal(got.length, want.length);
    want.forEach((x, i) => assert.ok(Math.abs(got[i] - x) < 1e-6, `${type} ${i}: ${got[i]} != ${x}`));
  };
  near(api.inclinedRotation(0.6, 0.8), [0.6, 0.8, 0, -0.8, 0.6, 0, 0, 0, 1]);
  const system = api.inclinedRestrain(3, 0, 0.6, 0.8, [10, 0, 0, 0, 20, 0, 0, 0, 5], [7, 0, 0]);
  const x = api.ldltSolve(9, system.slice(0, 9), system.slice(9));
  near(api.inclinedRestore(0, 0.6, 0.8, x), [(0.6 * 4.2) / 16.4, (0.8 * 4.2) / 16.4, 0]);
  near(api.halfBandwidth(3, [2, -1, 0, -1, 2, -1, 0, -1, 2]), [1]);
  near(api.bandFromDense(2, 1, [2, -1, -1, 2]), [2, 0, 2, -1]);
  near(api.bandLdltSolve(1, 2, [2, 0, 2, -1], [1, 1]), [1, 1]);
  assert.throws(() => api.inclinedRotation(1, 1), (e) => e.name === 'FrameError' && e.input === 'cos');
}
assert.equal(differences, 0,`${differences} replay differences`);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
