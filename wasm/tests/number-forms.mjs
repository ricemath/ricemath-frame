// Given the inventory, every offered form must exist and every omission must have a reason.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load, FrameError } from '../js/frame.js';

const m = await load(await readFile('target/wasm/ricemath_frame_wasm.wasm'));
const rows = (await readFile('docs/wasm-number-forms.tsv', 'utf8')).trimEnd().split('\n').slice(2).map((s) => s.split('\t'));
const page = await readFile('wasm/js/README.md', 'utf8');
for (const [module, fn, form, member, example, reason] of rows) {
  test(`Given ${module}.${fn} ${form}, when called, then it agrees with its reference`, () => {
    if (member === '-') { assert.ok(reason); assert.ok(page.includes(`${module}.${fn}`)); return; }
    const args = JSON.parse(example);
    for (const api of [m.f64, m.f32]) {
      assert.equal(typeof api[member], 'function', member);
      const plain = member.replace(/F32$|Ratio$/, '');
      if (form === 'f32') {
        const got = api[member](...args);
        assert.deepEqual(got, m.f32[plain](...args));
        const lists = got instanceof Float64Array ? [got] : Object.values(got);
        for (const list of lists) {
          for (const v of typeof list === 'number' ? [list] : list) assert.equal(v, Math.fround(v));
        }
      } else {
        const ratio = (v) => {
          if (Array.isArray(v)) return v.map(ratio);
          const [a, b] = String(v).split('.');
          const den = 10n ** BigInt(b?.length ?? 0);
          return { num: BigInt(a) * den + BigInt((v < 0 ? '-' : '') + (b ?? '0')), den };
        };
        const inputs = args.map(ratio);
        const got = api[member](...inputs);
        if (form === 'exact') assert.deepEqual(got, { num: 6n, den: 1n });
        else assert.deepEqual(got, m.f64[plain](...args));
        assert.deepEqual(api[member](...inputs.map((v) => !Array.isArray(v) && v.den === 1n ? v.num : v)), got);
      }
    }
  });
}
test('Given unsafe integers and invalid ratios, when rounded, then they are rejected', () => {
  for (const value of [2n ** 53n + 1n, 2n ** 63n, -(2n ** 63n) - 1n, { num: 1n, den: 0n }, { num: 2n ** 53n + 1n, den: 1n }]) {
    assert.throws(() => m.f64.fefUniformRatio(value, 4n), FrameError);
  }
  assert.doesNotThrow(() => m.f64.fefUniformRatio(2n ** 53n, 4n));
  assert.deepEqual(m.f64.frame3dAmplifyPDeltaAfRatio(2n ** 53n + 1n, 0n, 1n), { num: 2n ** 53n + 1n, den: 1n });
  assert.throws(() => m.f64.fefUniformRatio(1, 4n), FrameError);
});
test('Given values outside f32, when single precision is requested, then it is an error', () => {
  assert.throws(() => m.f64.fefUniformF32(2 ** 128, 4), FrameError);
});
test('Given the shared inventory, when coverage runs, then every requested form has a row', async () => {
  const source = (await readFile('docs/number-forms.tsv', 'utf8')).trimEnd().split('\n').slice(1);
  assert.equal(rows.length, source.length * 2);
  for (const line of source) {
    const [module, fn] = line.split('\t');
    assert.equal(rows.filter((r) => r[0] === module && r[1] === fn).length, 2);
  }
});

test('Given large fraction parts, when rounded, then the ratio rounds once and keeps its sign', () => {
  const value = { num: 2n ** 53n + 1n, den: 2n ** 53n + 3n };
  assert.equal(m.f64.localLoadRatio(value, 0n, 0n, 0n, 1n, 0n)[0], 1 - 2 ** -52);
  assert.equal(m.f64.localLoadRatio({ num: 1n, den: -2n }, 0n, 0n, 0n, 1n, 0n)[0], -0.5);
  assert.deepEqual(m.f64.frame3dAmplifyPDeltaAfRatio({ num: 6n, den: 2n }, { num: 100n, den: 2n }, 100n), { num: 6n, den: 1n });
  assert.throws(() => m.f64.frame3dAmplifyPDeltaAfRatio(1n, 1n, 1n), FrameError);
});

test('Given count and release parameters, when Ratio runs, then ordinary integer controls are kept', () => {
  assert.deepEqual(m.f64.releasedLocalStiffnessRatio(8n, 2n, 1n, 2n, 1), m.f64.releasedLocalStiffness(8, 2, 1, 2, 1));
  assert.deepEqual(m.f64.releasedFixedEndRatio(2n, 1, [0n, 0n, 4n, 0n, 0n, 0n]), m.f64.releasedFixedEnd(2, 1, [0, 0, 4, 0, 0, 0]));
  assert.deepEqual(m.f64.halfBandwidthRatio(2, [4n, 1n, 1n, 3n]), m.f64.halfBandwidth(2, [4, 1, 1, 3]));
});
