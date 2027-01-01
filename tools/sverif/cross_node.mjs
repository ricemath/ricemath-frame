// Fresh calls through the WebAssembly and Office.js public surfaces.
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { load } from '../../wasm/js/frame.js';
const module = await load(await readFile('target/wasm32-unknown-unknown/release/ricemath_frame_wasm.wasm'));
const excel = process.argv[2] === 'excel';
let functions;
if (excel) {
  const { setEngine } = await import('../../excel/src/engine.ts');
  functions = await import('../../excel/src/functions.ts');
  setEngine(module);
}
const view = new DataView(new ArrayBuffer(8));
const decode = x => {
  if (Array.isArray(x)) return x.map(decode);
  if (x && typeof x === 'object') return Object.fromEntries(Object.entries(x).map(([k,v]) => [k,decode(v)]));
  view.setBigUint64(0,BigInt(x),true); return view.getFloat64(0,true);
};
const encode = x => {
  if (Array.isArray(x) || ArrayBuffer.isView(x)) return Array.from(x,encode);
  if (x === null || x === undefined) return null;
  view.setFloat64(0,x,true); return view.getBigUint64(0,true).toString();
};
function modelValues(model) {
  const groups = ['nodes', model.bars ? 'bars' : 'members', 'supports', 'loads'];
  if (!model.bars) groups.push('member_loads');
  const rows = groups.map(g => model[g] ?? []);
  return [...rows.map(r => r.length), ...rows.flat(Infinity)];
}
function invoke(name,args) {
  const model = args[0] && !Array.isArray(args[0]) && typeof args[0] === 'object';
  let actual = args;
  let size;
  if (model) {
    const n = args[0].nodes.length * (args[0].bars ? 2 : 3);
    const packed = modelValues(args[0]);
    size = n;
    actual = [packed];
    if (name === 'frame_solve_p_delta') actual.push(args[1],args[2]);
    else if (name.endsWith('imposed')) actual.push(args[1].length,args[1],args[2]);
    else if (name !== 'truss_solve' && name !== 'frame_solve') actual.push(args[1]);
  }
  let output;
  if (excel) {
    let arranged = actual;
    if (name.endsWith('imposed')) arranged = [actual[0],actual[2],actual[3]];
    arranged = arranged.map(v => Array.isArray(v) ? [v.flat(Infinity)] : v);
    if (model) arranged = [...arranged, ...args.slice(name === 'frame_solve_p_delta' ? 3 : name.endsWith('imposed') ? 3 : name === 'frame_solve' || name === 'truss_solve' ? 1 : 2).map(v => [v])];
    output = functions[name](...arranged).flat(Infinity);
  } else output = [...module.f64.call(name,actual)];
  if (model) {
    if (name === 'member_end_forces' || name.startsWith('bar_')) args.at(-1).splice(0,Infinity,...output);
    else {
      args.at(-2).splice(0,Infinity,...output.slice(0,size));
      args.at(-1).splice(0,Infinity,...output.slice(size,2*size));
    }
    output = null;
  }
  return {result: encode(output), args:args.map(v => Array.isArray(v) ? encode(v) : null)};
}
for await (const line of createInterface({input: process.stdin})) {
  const {Name:name,Args:bits} = JSON.parse(line);
  try { console.log(JSON.stringify(invoke(name,decode(bits)))); }
  catch (error) {
    if (error.status === undefined && (!excel || !/^#(?:NUM|VALUE)!/.test(error.message))) throw error;
    const kind = error.status === undefined ? error.message.startsWith('#NUM!') ? 1 : 2 : error.status % 256;
    if (![1,2,3].includes(kind)) throw error;
    console.log(JSON.stringify({error:['','InvalidInputError','UnstableError','NoValueError'][kind]}));
  }
}
