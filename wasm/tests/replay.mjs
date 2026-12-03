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
assert.equal(differences, 0, `${differences} replay differences`);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
