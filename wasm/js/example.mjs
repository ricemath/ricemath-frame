// Example of docs/wasm.md: node wasm/js/example.mjs target/wasm/ricemath_frame_wasm.wasm
import { readFile } from 'node:fs/promises';
import { load, FrameError } from './frame.js';

const m = await load(await readFile(process.argv[2]));
const show = (label, value) => console.log(`${label}: ${Array.from(value).join(' ')}`);

console.log(`version ${m.version}`);
show('fefUniform(10, 4)', m.f64.fefUniform(10, 4));
show('trussGlobalStiffness', m.f64.trussGlobalStiffness(200e9, 0.002, 0, 0, 3, 4));
show('sectionForcesPoint f32', m.f32.sectionForcesPoint([0, 0, 0, 0, 0, 0], 10, 2, 4, 3));
show('ldltSolve', m.f64.ldltSolve(4, [4, 1, 1, 3], [1, 2]));
try {
  m.f64.fefUniform(10, -4);
} catch (e) {
  if (!(e instanceof FrameError)) throw e;
  console.log(`error: ${e.status} ${e.code} ${e.input} ${e.reason}`);
}
