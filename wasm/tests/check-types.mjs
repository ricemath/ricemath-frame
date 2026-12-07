// Given the wrapper and declarations, their value exports and precision members must agree.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/frame.js';

const js = await readFile(new URL('../js/frame.js', import.meta.url), 'utf8');
const ts = await readFile(new URL('../js/frame.d.ts', import.meta.url), 'utf8');
const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
const names = (text, re) => [...text.matchAll(re)].map((m) => m[1]).sort();
assert.doesNotMatch(js, /export\s*(?:\{|default\b)/);
const values = /^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/gm;
assert.deepEqual(names(js, values), Object.keys(wrapper).sort());
assert.deepEqual(names(ts, values), Object.keys(wrapper).sort());
const m = await wrapper.load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_frame_wasm.wasm'));
const body = ts.match(/export interface Functions\s*\{([^}]+)\}/)?.[1];
assert.ok(body, 'Functions interface is present');
const members = names(body, /^\s*(\w+)\s*[:(]/gm);
assert.deepEqual(members, Object.keys(m.f64).sort());
assert.deepEqual(members, Object.keys(m.f32).sort());
assert.equal(pkg.private, undefined, 'package.json has no private key');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${Object.keys(wrapper).length} value exports, ${members.length} Functions members`);
