// Given the WebAssembly build, when a function gets measured numbers, then value, stdDev and gradient
// agree with tests/data/uncertain_reference.tsv, the plain call keeps its bits, and the errors name the input.
// Run after the WebAssembly build step of tools/gate.sh: node --test wasm/tests/uncertain.mjs
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { FrameError, load } from '../js/frame.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasm = process.argv.find((a) => a.endsWith('.wasm')) ?? `${root}target/wasm/ricemath_frame_wasm.wasm`;
const camel = (s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());

async function rows() {
  const text = await readFile(`${root}tests/data/uncertain_reference.tsv`, 'utf8');
  const byFunction = new Map();
  for (const line of text.split('\n')) {
    if (line === '' || line.startsWith('#')) continue;
    const f = line.split('\t');
    const key = `${f[0]}\t${f[1]}`;
    if (!byFunction.has(key)) byFunction.set(key, []);
    byFunction.get(key).push([Number(f[2]), Number(f[3]), Number(f[4])]);
  }
  return byFunction;
}

const mod = await load(await readFile(wasm));
const fn = mod.f64;

test('gradient agrees with the reference file, with std_dev 0 and with std_dev above 0', async () => {
  let checked = 0;
  for (const [key, list] of await rows()) {
    const [name, inputs] = key.split('\t');
    const x = inputs.split(',').map(Number);
    const plain = fn[camel(name)](...x);
    const exact = fn[camel(name)](...x.map((value) => ({ value, stdDev: 0 })));
    const sized = fn[camel(name)](...x.map((value) => ({ value, stdDev: Math.abs(value) * 1e-6 })));
    assert.equal(exact.value.length, plain.length);
    for (let k = 0; k < plain.length; k += 1) {
      assert.ok(Object.is(exact.value[k], plain[k]) || exact.value[k] === plain[k], `${name}: value bits`);
      if (exact.unavailable[String(k)] === undefined) assert.equal(exact.stdDev[k], 0, `${name}: exact input`);
    }
    for (const [o, i, want] of list) {
      for (const r of [exact, sized]) {
        const got = r.gradient[o * r.inputs + i];
        const ok = want === 0 ? Math.abs(got) <= 1e-12 : Math.abs((got - want) / want) <= 1e-9;
        assert.ok(ok, `${name} ${inputs} out ${o} in ${i}: ${got} vs ${want}`);
      }
    }
    const variance = new Map();
    for (const [o, i, want] of list) variance.set(o, (variance.get(o) ?? 0) + (want * Math.abs(x[i]) * 1e-6) ** 2);
    for (const [o, v] of variance) {
      const want = Math.sqrt(v);
      const got = sized.stdDev[o];
      const ok = want === 0 ? got === 0 : Math.abs((got - want) / want) <= 1e-9;
      assert.ok(ok, `${name} ${inputs} out ${o} std_dev: ${got} vs ${want}`);
    }
    checked += 1;
  }
  assert.ok(checked >= 8);
});

test('the plain call gives a Float64Array with the same bits as the call by name', () => {
  const plain = fn.fefUniform(-10, 4);
  assert.ok(plain instanceof Float64Array);
  assert.deepEqual([...plain], [...fn.call('fef_uniform', [-10, 4])]);
});

test('a negative std_dev gives an error that names std_dev and the input', () => {
  assert.throws(
    () => fn.fefUniform({ value: -10, stdDev: -1 }, 4),
    (e) => e instanceof FrameError && e.code === 'bad_std_dev' && e.input === 'w' && /std_dev/.test(e.message),
  );
  assert.throws(() => fn.fefUniform({ value: -10, stdDev: Number.NaN }, 4), /std_dev/);
});

test('a nominal value outside the range is an error as in the plain call', () => {
  assert.throws(() => fn.fefUniform({ value: -10, stdDev: 0.1 }, { value: -4, stdDev: 0.1 }), FrameError);
});

test('near the end of the range the result is full and has a near_limit warning', () => {
  const warn = console.warn;
  const seen = [];
  console.warn = (m) => seen.push(m);
  try {
    const r = fn.fefPoint({ value: 10, stdDev: 0 }, { value: 4.9, stdDev: 0.1 }, { value: 5, stdDev: 0 });
    assert.ok(r.warnings.some((w) => w.startsWith('near_limit') && w.includes(' a:')));
    assert.deepEqual(seen, r.warnings);
    assert.equal(r.value.length, 6);
  } finally {
    console.warn = warn;
  }
});

test('an Uncertain object gives a clear error', () => {
  class Uncertain {
    constructor() {
      this.value = 1;
      this.stdDev = 0.1;
    }
  }
  assert.throws(() => fn.fefUniform(new Uncertain(), 4), /Uncertain object would lose its correlations/);
});
