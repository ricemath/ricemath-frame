// Authoring aid for wasm/js/README.md and docs/c-api.md. It copies the plain words from
// docs/pages/functions.md and runs every example, so no printed result is typed by hand.
// Run from the repository root: node docs/worker-notes/gen_pages.mjs
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';

const B = 'https://github.com/ricemath/ricemath-frame/blob/main/';
const read = (p) => readFileSync(p, 'utf8');
const { load } = await import(new URL('../../wasm/js/frame.js', import.meta.url));
const mod = await load(readFileSync('target/wasm/ricemath_frame_wasm.wasm'));

// ---------- functions.md ----------
const fm = read('docs/pages/functions.md');
const secs = {};
let cur = null;
for (const line of fm.split('\n')) {
  if (line.startsWith('### ')) { cur = line.slice(4).replace(/`/g, '').trim(); secs[cur] = {}; continue; }
  if (line.startsWith('#')) { cur = null; continue; }
  if (!cur) continue;
  const m = /^(?:- )?\*\*(In plain words|Inputs|Result|It fails when|Method):\*\* (.*)$/.exec(line);
  if (m) secs[cur][m[1]] = m[2];
  if (line.startsWith('**In plain words:**')) secs[cur].line = line;
}
const intro = fm.split('## In plain words\n')[1].split('\n## ')[0].trim();
const footer = fm.slice(fm.indexOf('\n---\n') + 1).trim();
const langLine = fm.split('\n').find((l) => l.startsWith('**Languages:**'));

// ---------- helpers ----------
const camel = (s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const lit = (x) => (Number.isInteger(x) ? `${x}.0` : String(x));
const cap = (s) => s.charAt(0).toUpperCase() + s.slice(1);
function unitFor(name, meaning) {
  if (/area of|cross-section area|^the area|area \(/.test(meaning) || (name === 'a' && /area/.test(meaning))) return 'length²';
  if (/second moment/.test(meaning)) return 'length⁴';
  if (/modulus of elasticity|shear modulus/.test(meaning)) return 'force per area';
  if (/temperature/.test(meaning) && name !== 'alpha') return 'temperature';
  const map = { e: 'force per area', g: 'force per area', i: 'length⁴', l: 'length', x: 'length', a: 'length', b: 'length',
    depth: 'length', w: 'force per length', w1: 'force per length', w2: 'force per length', n: 'force per length',
    qx: 'force per length', qy: 'force per length', p: 'force', m: 'force × length', alpha: '1 per degree',
    start: 'length', end: 'length', q: 'force; moment', d: 'length; radian', fef: 'force; moment', release: 'none', n_: 'none' };
  return map[name] ?? 'consistent units';
}
/** Rows [names, meaning, unit, limits] from the Inputs line of functions.md. */
function parseInputs(prose) {
  const rows = [];
  for (const s of prose.split(/\. (?=`)/)) {
    const m = /^((?:`[\w]+`(?:, | and )?)+) (?:is|are) (.*?)\.?$/.exec(s.trim());
    if (!m) continue;
    const names = [...m[1].matchAll(/`(\w+)`/g)].map((x) => x[1]);
    let meaning = m[2];
    let limits = '';
    let unit = '';
    const p = /\(([^()]*)\)/.exec(meaning);
    if (p) {
      meaning = meaning.replace(p[0], '').replace(/\s+/g, ' ').trim();
      const parts = p[1].split(', ');
      if (/more than|from |finite|up to|less|whole/.test(parts[0]) && parts.length === 1) limits = p[1];
      else { unit = parts[0]; limits = parts.slice(1).join(', '); }
    }
    const long = meaning.split('. ');
    meaning = long[0].replace(/\.$/, '');
    if (long.length > 1 && !limits) limits = long.slice(1).join('. ').replace(/\.$/, '').replace(/^Both are finite and they are not the same point$/, 'finite; the two points differ');
    for (const n of names) rows.push([n, cap(meaning), unit || unitFor(n, meaning), limits || 'finite']);
  }
  return rows;
}

// ---------- the 22 functions ----------
const EX = {
  work_len: [6],
  frame_local_stiffness: [2e8, 0.01, 8e-5, 4],
  frame_global_stiffness: [2e8, 0.01, 8e-5, [0, 0], [4, 3]],
  truss_global_stiffness: [2e8, 0.004, [0, 0], [4, 3]],
  released_local_stiffness: [2e8, 0.01, 8e-5, 4, 1],
  fef_uniform: [10, 4],
  fef_partial_uniform: [10, 1, 3, 4],
  fef_point: [20, 2, 4],
  fef_couple: [15, 1, 4],
  fef_linear: [0, 10, 0, 4, 4],
  fef_axial_uniform: [5, 4],
  fef_axial_point: [20, 1, 4],
  fef_thermal: [2e8, 0.01, 8e-5, 1.2e-5, 20, 10, 0.3],
  released_fixed_end: [4, [0, -20, -13.33, 0, -20, 13.33], 1],
  local_load: [3, -5, [0, 0], [4, 3]],
  projected_load: [-2, [0, 0], [4, 3]],
  section_forces: [[0, 20, 13.33, 0, 20, -13.33], 10, 0, 4, 2],
  section_deflection: [[0, 0, 0, 0, -0.002, 0.0005], 2e8, 8e-5, 10, 4, 2],
};
const ORDER = ['work_len', 'frame_local_stiffness', 'frame_global_stiffness', 'truss_global_stiffness',
  'released_local_stiffness', 'fef_uniform', 'fef_partial_uniform', 'fef_point', 'fef_couple', 'fef_linear',
  'fef_axial_uniform', 'fef_axial_point', 'fef_thermal', 'released_fixed_end', 'local_load', 'projected_load',
  'truss_solve', 'bar_forces', 'frame_solve', 'member_end_forces', 'section_forces', 'section_deflection'];
const MODEL = new Set(['truss_solve', 'bar_forces', 'frame_solve', 'member_end_forces']);

// Models for the solver examples (test numbers in consistent units).
const TRUSS_JS = `const truss = [3, 3, 2, 1,
  [0, 0, 4, 0, 2, 3], // nodes: x, y
  [0, 1, 2e8, 0.004, 1, 2, 2e8, 0.004, 0, 2, 2e8, 0.004], // bars: start, end, e, area
  [0, 1, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0], // supports: node, fix x, y, rotation, spring x, y, rotation
  [2, 10, -20, 0]]; // load: node, fx, fy, mz`;
const FRAME_JS = `const frame = [2, 1, 1, 1, 0,
  [0, 0, 4, 0], // nodes: x, y
  [0, 1, 2e8, 0.01, 8e-5, 0], // member: start, end, e, area, inertia, release
  [0, 1, 1, 1, 0, 0, 0], // support: node, fix x, y, rotation, spring x, y, rotation
  [1, 0, -10, 0]]; // load: node, fx, fy, mz`;
const JS_MODEL = {
  truss_solve: `${TRUSS_JS}\nconst r = m.f64.trussSolve(...truss);\nconsole.log(Array.from(r.disp).join(' '));\nconsole.log(Array.from(r.react).join(' '));`,
  bar_forces: `${TRUSS_JS}\nconst r = m.f64.trussSolve(...truss);\nconst f = m.f64.barForces(...truss, r.disp);\nconsole.log(Array.from(f).join(' '));`,
  frame_solve: `${FRAME_JS}\nconst r = m.f64.frameSolve(...frame);\nconsole.log(Array.from(r.disp).join(' '));\nconsole.log(Array.from(r.react).join(' '));`,
  member_end_forces: `${FRAME_JS}\nconst r = m.f64.frameSolve(...frame);\nconst f = m.f64.memberEndForces(...frame, r.disp);\nconsole.log(Array.from(f).join(' '));`,
};
const C_TRUSS = `const double nodes[3][2] = {{0, 0}, {4, 0}, {2, 3}};
const rm_frame_bar bars[3] = {{0, 1, 2e8, 0.004}, {1, 2, 2e8, 0.004}, {0, 2, 2e8, 0.004}};
const rm_frame_support supports[2] = {{0, {1, 1, 0}, {0, 0, 0}}, {1, {0, 1, 0}, {0, 0, 0}}};
const rm_frame_nodal_load loads[1] = {{2, {10, -20, 0}}};
const rm_frame_truss model = {nodes, 3, bars, 3, supports, 2, loads, 1};
double work[42]; /* work_len(6) = 6 * 7 */
double disp[6]; double react[6];
int32_t status = rm_frame_truss_solve(&model, work, 42, disp, 6, react, 6, NULL);`;
const C_FRAME = `const double nodes[2][2] = {{0, 0}, {4, 0}};
const rm_frame_member members[1] = {{0, 1, 2e8, 0.01, 8e-5, RM_FRAME_RELEASE_NEITHER}};
const rm_frame_support supports[1] = {{0, {1, 1, 1}, {0, 0, 0}}};
const rm_frame_nodal_load loads[1] = {{1, {0, -10, 0}}};
const rm_frame_frame model = {nodes, 2, members, 1, supports, 1, loads, 1, NULL, 0};
double work[springWork]; /* work_len(6) = 6 * 7 */
double disp[6]; double react[6];
int32_t status = rm_frame_frame_solve(&model, work, 42, disp, 6, react, 6, NULL);`.replace('springWork', '42');
const PRINT = (name, n) => `for (int k = 0; k < ${n}; k++) printf(k ? " %.15g" : "${name} %.15g", ${name}[k]);\nprintf("\\n");`;
const C_MODEL = {
  truss_solve: `${C_TRUSS}\nprintf("status %d\\n", (int)status);\n${PRINT('disp', 6)}\n${PRINT('react', 6)}`,
  bar_forces: `${C_TRUSS}\ndouble forces[3];\nstatus = rm_frame_bar_forces(&model, disp, 6, forces, 3, NULL);\nprintf("status %d\\n", (int)status);\n${PRINT('forces', 3)}`,
  frame_solve: `${C_FRAME}\nprintf("status %d\\n", (int)status);\n${PRINT('disp', 6)}\n${PRINT('react', 6)}`,
  member_end_forces: `${C_FRAME}\ndouble forces[1][6];\nstatus = rm_frame_member_end_forces(&model, disp, 6, forces, 1, NULL);\nprintf("status %d\\n", (int)status);\n${PRINT('forces[0]', 6).replace(/forces\[0\]/g, 'forces[0]')}`,
};

// ---------- header ----------
const header = read('capi/include/ricemath_frame.h');
function cDecl(name) {
  const m = new RegExp(`int32_t rm_frame_${name}\\((.*)\\);`).exec(header);
  if (!m) throw new Error(`no declaration of ${name}`);
  return { text: m[0], params: m[1].split(', ') };
}

// ---------- run an example ----------
function runJs(code) {
  const lines = [];
  const old = console.log;
  console.log = (...a) => lines.push(a.join(' '));
  try {
    // eslint-disable-next-line no-new-func
    new Function('m', code)(mod);
  } finally { console.log = old; }
  return lines.join('\n');
}
function jsLiteral(a) { return Array.isArray(a) ? `[${a.join(', ')}]` : String(a); }
function jsExample(name) {
  if (MODEL.has(name)) return JS_MODEL[name];
  const args = EX[name].map(jsLiteral).join(', ');
  const fn = camel(name);
  if (name === 'work_len') return `console.log(m.f64.${fn}(${args})[0]);`;
  const n = { frame_local_stiffness: 36, frame_global_stiffness: 36, released_local_stiffness: 36, truss_global_stiffness: 16 }[name];
  const body = `const r = m.f64.${fn}(${args});\n`;
  if (n) {
    const w = Math.sqrt(n);
    return `${body}for (let k = 0; k < ${n}; k += ${w}) console.log(Array.from(r.slice(k, k + ${w})).join(' '));`;
  }
  return `${body}console.log(Array.from(r).join(' '));`;
}
function cExample(name) {
  if (MODEL.has(name)) return C_MODEL[name];
  const { params } = cDecl(name);
  const out = params[params.length - 2];
  const detailless = params.slice(0, -2);
  const decls = [];
  const args = [];
  let ai = 0;
  for (const p of detailless) {
    const v = EX[name][ai++];
    const arr = /(\w+)\[(\d+)\]$/.exec(p);
    if (arr) { decls.push(`const double ${arr[1]}[${arr[2]}] = {${v.map(lit).join(', ')}};`); args.push(arr[1]); }
    else if (p.startsWith('int32_t')) args.push(String(v));
    else args.push(lit(v));
  }
  const cname = `rm_frame_${name}`;
  if (name === 'work_len') {
    return `size_t length;\nint32_t status = ${cname}(${args[0].replace('.0', '')}, &length, NULL);\nprintf("status %d\\n", (int)status);\nprintf("length %zu\\n", length);`.replace('%zu', '%lu').replace('length);', '(unsigned long)length);');
  }
  const size = Number(/\[(\d+)\]/.exec(out)[1]);
  const rows = { 36: 6, 16: 4 }[size];
  decls.push(`double out[${size}];`);
  const call = `int32_t status = ${cname}(${[...args, 'out', 'NULL'].join(', ')});`;
  const show = rows
    ? `for (int r = 0; r < ${rows}; r++) {\n  for (int c = 0; c < ${rows}; c++) printf(c ? " %.6g" : "%.6g", out[r * ${rows} + c]);\n  printf("\\n");\n}`
    : `for (int k = 0; k < ${size}; k++) printf(k ? " %.6g" : "%.6g", out[k]);\nprintf("\\n");`;
  return `${decls.join('\n')}\n${call}\nprintf("status %d\\n", (int)status);\n${show}`;
}
mkdirSync('target/pages', { recursive: true });
function runC(snippets, extra = '') {
  const src = `#include "ricemath_frame.h"\n#include <stdio.h>\nint main(void) {\n${snippets.map((s) => `{\n${s}\n}`).join('\n')}\n${extra}return 0;\n}\n`;
  writeFileSync('target/pages/gen.c', src);
  execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-pedantic', '-I', 'capi/include', 'target/pages/gen.c',
    'target/release/libricemath_frame_capi.a', '-ldl', '-lpthread', '-lm', '-o', 'target/pages/gen']);
  return execFileSync('target/pages/gen', { encoding: 'utf8' });
}
function runCProgram(code) {
  writeFileSync('target/pages/prog.c', code);
  execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-pedantic', '-I', 'capi/include', 'target/pages/prog.c',
    'target/release/libricemath_frame_capi.a', '-ldl', '-lpthread', '-lm', '-o', 'target/pages/prog']);
  return execFileSync('target/pages/prog', { encoding: 'utf8' });
}
// Run all C snippets together, one block each, and split the output at a marker line.
const cSnips = ORDER.map(cExample);
const marked = cSnips.map((s, i) => `${s}\nprintf("@@%d\\n", ${i});`);
const cOutAll = runC(marked).split(/@@\d+\n/);
const cOut = Object.fromEntries(ORDER.map((n, i) => [n, cOutAll[i].trimEnd()]));
const jsOut = Object.fromEntries(ORDER.map((n) => [n, runJs(jsExample(n)).trimEnd()]));

// ---------- per-function sections ----------
const UNSTABLE = new Set(['truss_solve', 'frame_solve']);
function errorsText(name, lang) {
  const f = secs[name === 'work_len' ? 'work_len' : name]['It fails when'];
  const kinds = lang === 'js'
    ? 'It throws `FrameError`. `e.code` is `invalid_input` for a bad value, `no_value` when a result is not finite' + (UNSTABLE.has(name) ? ', and `unstable` for a mechanism' : '') + '.'
    : 'It returns a non-zero code. The kind is `RM_FRAME_INVALID_INPUT` for a bad value, `RM_FRAME_NO_VALUE` when a result is not finite' + (UNSTABLE.has(name) ? ', and `RM_FRAME_UNSTABLE` for a mechanism' : '') + '. A null pointer gives `RM_FRAME_NULL_POINTER`.';
  const fix = UNSTABLE.has(name)
    ? 'Add supports until the structure cannot move without bending, and check the lists and counts.'
    : 'Correct the input that the error names (`' + (lang === 'js' ? 'e.input' : 'detail.field') + '`) so that it meets its limits.';
  return `- **Errors:** ${kinds} Cause: ${(lang === "js" ? f.replace(/`(\w+)`/g, (_, x) => "`" + camel(x) + "`") : f).replace(/\.$/, "")}. What to correct: ${fix}`;
}
function resultText(name, lang) {
  const r = cap(secs[name].Result);
  if (lang === 'js') {
    if (name === 'work_len') return '`Float64Array` with one number (a count, no unit): the work count. ' + r;
    if (name === 'truss_solve' || name === 'frame_solve') return 'Object `{ disp, react }`. Each field is a `Float64Array` of length `n`. `disp` is in length and radian. `react` is in force and moment. ' + r;
    return '`Float64Array`; a matrix is row-major. ' + r;
  }
  return 'Written to `out` when the status is 0. ' + r;
}
const FALLBACK = {};
const RELEASE_ROW = ['release', 'Which end is a hinge: `Neither` 0, `Start` 1, `End` 2 or `Both` 3.', 'none', '0 to 3'];
function inputRows(name) {
  const own = parseInputs(secs[name]['Inputs']);
  const names = cDecl(name).params.slice(0, -2).map((p) => /(\w+)(\[\d+\])?$/.exec(p)[1]);
  return names.map((n) => own.find((r) => r[0] === n) ?? (n === 'release' ? RELEASE_ROW : FALLBACK[n]) ?? [n, '', 'consistent units', 'finite']);
}
for (const n of ORDER.filter((x) => !MODEL.has(x) && x !== 'work_len')) {
  for (const r of parseInputs(secs[n]['Inputs'])) FALLBACK[r[0]] ??= r;
}
function jsInputs(name) {
  if (name === 'work_len') return [['n', 'number', 'count', 'The count of degrees of freedom.', 'whole number, 0 to 2^53']];
  if (name === 'truss_solve') return [['truss', 'list of `number` and `number[]` (`Arg[]`), spread into the call', 'length, force, force per area, area', 'The model. First the counts `nodes, bars, supports, loads`. Then the node rows (x, y), the bar rows (start, end, e, area), the support rows (node, fix x, y, rotation as 0 or 1, spring x, y, rotation) and the load rows (node, fx, fy, mz).', 'node numbers must exist; all numbers finite; `e` and area more than 0; no rotation, moment or rotation spring']];
  if (name === 'frame_solve') return [['frame', 'list of `number` and `number[]` (`Arg[]`), spread into the call', 'length, force, force per area, area, length⁴', 'The model. First the counts `nodes, members, supports, loads, member loads`. Then the node rows, the member rows (start, end, e, area, inertia, release 0 to 3), the support rows, the load rows and the member-load rows (member, six end forces from a `fef` function).', 'node and member numbers must exist; all numbers finite; `e`, area and inertia more than 0; a support part is not both fixed and on a spring']];
  if (name === 'bar_forces') return [['truss', 'list (`Arg[]`)', 'as for `trussSolve`', 'The same model as for the solve.', 'valid truss'], ['disp', '`Float64Array`', 'length; radian', 'The `disp` result of `trussSolve`.', 'exactly 2 numbers for each node']];
  if (name === 'member_end_forces') return [['frame', 'list (`Arg[]`)', 'as for `frameSolve`', 'The same model as for the solve.', 'valid frame'], ['disp', '`Float64Array`', 'length; radian', 'The `disp` result of `frameSolve`.', 'exactly 3 numbers for each node']];
  return inputRows(name).map(([n, mean, unit, lim]) => {
    const list = /^(start|end|q|d|fef)$/.test(n);
    return [camel(n), list ? '`number[]`' : '`number`', unit, mean, lim];
  });
}
const cType = (p) => {
  const m = /^(const )?(\w+)(?: \*)?\s*\*?(\w+)(\[\d+\])?$/.exec(p.replace(/\s+/g, ' '));
  return m;
};
function cInputs(name) {
  if (MODEL.has(name)) {
    const model = name.startsWith('truss') || name === 'bar_forces' ? 'rm_frame_truss' : 'rm_frame_frame';
    const rows = [['model', `\`const ${model} *\``, 'see Number types', 'The model: nodes, members or bars, supports, loads. A model array may be NULL only when its count is 0.', 'must not be NULL; valid model']];
    if (name.endsWith('solve')) rows.push(['work, work_len', '`double *`, `size_t`', 'none', 'Scratch memory that you own.', 'at least `n * (n + 1)` values (see `work_len`)'], ['disp, disp_len', '`double *`, `size_t`', 'length; radian', 'Filled with the node movements.', 'exactly `n` values'], ['react, react_len', '`double *`, `size_t`', 'force; moment', 'Filled with the support forces.', 'exactly `n` values']);
    else rows.push(['disp, disp_len', '`const double *`, `size_t`', 'length; radian', 'The movements from the solve.', 'exactly `n` values'], ['out, out_len', name === 'bar_forces' ? '`double *`, `size_t`' : '`double (*)[6]`, `size_t`', 'force; moment', name === 'bar_forces' ? 'Filled with one axial force for each bar.' : 'Filled with six end forces for each member.', name === 'bar_forces' ? '`out_len` equals the bar count' : '`out_len` equals the member count']);
    rows.push(['detail', '`rm_frame_error_detail *`', 'none', 'Receives the error detail.', 'may be NULL']);
    return rows;
  }
  const { params } = cDecl(name);
  const prose = name === 'work_len' ? [['n', 'The count of degrees of freedom.', 'count', 'whole number']] : inputRows(name);
  const rows = [];
  for (const p of params.slice(0, -2)) {
    const nm = /(\w+)(\[\d+\])?$/.exec(p)[1];
    const ty = p.replace(/\s*\w+(\[\d+\])?$/, '') + (/\[(\d+)\]/.exec(p) ? ` [${/\[(\d+)\]/.exec(p)[1]}]` : '');
    const row = prose.find((r) => r[0] === nm);
    const arrNull = /\[/.test(p) ? 'must not be NULL' : '';
    rows.push([nm, `\`${ty}\``, row ? row[2] : 'none', row ? row[1] : '', [row ? row[3] : '', arrNull].filter(Boolean).join('; ')]);
  }
  const out = params[params.length - 2];
  rows.push(['out', `\`${out.replace(/\s*out/, ' out').replace(/ out/, '')}\``.replace('``', '`'), 'see Result', 'You own this memory. The function writes it only when it returns 0.', 'must not be NULL']);
  rows.push(['detail', '`rm_frame_error_detail *`', 'none', 'Receives the error detail.', 'may be NULL']);
  return rows;
}
const table = (rows) => ['| Name | Type | Unit | Meaning | Limits |', '| --- | --- | --- | --- | --- |',
  ...rows.map((r) => `| \`${r[0]}\` | ${r[1].startsWith('`') || r[1].startsWith('see') ? r[1] : `\`${r[1]}\``} | ${r[2]} | ${r[3]} | ${r[4]} |`)].join('\n');

function section(name, lang) {
  const title = lang === 'js' ? camel(name) : name;
  const s = secs[name];
  const call = lang === 'js'
    ? (MODEL.has(name) ? `\`const r = m.f64.${camel(name)}(...model${name === 'bar_forces' || name === 'member_end_forces' ? ', disp' : ''});\`` : `\`m.f64.${camel(name)}(${(name === 'work_len' ? ['n'] : inputRows(name).map((r) => camel(r[0]))).join(', ')})\``)
    : `\`${cDecl(name).text.replace(/\s+/g, ' ')}\``;
  const single = lang === 'js'
    ? `- **Single precision:** \`m.f32.${camel(name)}\` takes the same arguments. It rounds each number to f32, and it widens the result to f64.\n`
    : (name === 'work_len' ? '- **Single precision:** none. `rm_frame_work_len` counts values and has the same form for both precisions.\n'
      : `- **Single precision:** \`rm_frame_${name}_f32\` has the same arguments with \`float\` in place of \`double\`.\n`);
  const ex = lang === 'js' ? jsExample(name) : cExample(name);
  const outp = lang === 'js' ? jsOut[name] : cOut[name];
  return `### ${title}

${s.line}
- **Call:** ${call}
- **Inputs:**

${table(lang === 'js' ? jsInputs(name) : cInputs(name))}

- **Result:** ${resultText(name, lang)}
${errorsText(name, lang)}
${single}- **Method:** ${s.Method}
- **Example:**

\`\`\`${lang === 'js' ? 'js' : 'c'}
${ex}
\`\`\`

\`\`\`text
${outp}
\`\`\`
`;
}

// ---------- accuracy ----------
const rep = JSON.parse(read('docs/validation-report.json'));
const worst = (t) => Math.max(...rep.filter((r) => r.type === t).map((r) => r.worst));
const rows = rep.reduce((a, r) => a + r.rows, 0);
const accuracy = `The library results were compared with an independent calculation made with the Python package \`mpmath\` at high precision. The comparison covers ${rep.length / 2} functions, in f64 and f32, and ${rows} test rows in all. For each row, the report measures the error as a multiple of the machine epsilon (the smallest relative step of the number type). The largest measured ratio is ${worst('f64').toPrecision(4)} for f64 and ${worst('f32').toPrecision(4)} for f32. This is a measured ratio, not a percentage, and it is no guarantee for each model. The calculation is linear elastic, small-displacement and plane. The library does not check a member against a design standard.`;

const idx = (lang) => ORDER.map((n) => {
  const t = lang === 'js' ? camel(n) : n;
  const link = lang === 'js' ? camel(n).toLowerCase() : n.replace(/_/g, '_');
  return `| [\`${t}\`](#${link}) | ${secs[n]['In plain words'].split('. ')[0].replace(/\.$/, '')}. |`;
}).join('\n');

// ---------- JS page ----------
const jsQuick1 = `import { load } from '@ricemath/frame';

const m = await load();
console.log(m.version);
const r = m.f64.fefUniform(10, 4);
console.log(Array.from(r).join(' '));`;
const jsQuick2 = `import { load, FrameError } from '@ricemath/frame';

const m = await load();
try {
  m.f64.fefUniform(10, -4);
} catch (e) {
  if (e instanceof FrameError) console.log(e.status, e.code, e.input, e.reason);
}`;
function runNodeProgram(code) {
  writeFileSync('target/pages/q.mjs', code.replace("'@ricemath/frame'", `'${new URL('../../wasm/js/frame.js', import.meta.url).pathname}'`).replace('await load()', "await load(readFileSync('target/wasm/ricemath_frame_wasm.wasm'))").replace(/^/, "import { readFileSync } from 'node:fs';\n"));
  return execFileSync('node', ['target/pages/q.mjs'], { encoding: 'utf8' }).trimEnd();
}
const jsQ1 = runNodeProgram(jsQuick1);
const jsQ2 = runNodeProgram(jsQuick2);

const JS_TECH = read('docs/wasm.md').split('\n').length ? '' : '';
const jsFile = `# @ricemath/frame, for JavaScript and TypeScript

${langLine}

${intro}

The package \`@ricemath/frame\` brings the library to JavaScript and TypeScript. Every number comes from a WebAssembly module (\`ricemath_frame_wasm.wasm\`) that the package holds. The JavaScript wrapper computes nothing. TypeScript types are in the package.

## Install

\`\`\`sh
npm install @ricemath/frame
\`\`\`

- Versions: use Node 22 or later. A browser needs WebAssembly and ES modules; the current browsers have both.
- The package is an ES module only. Use \`import\`, not \`require\`.
- Platforms: the package has no native code, so it runs on any system that runs Node 22 or a current browser.
- Import line: \`import { load, FrameError, STATUS } from '@ricemath/frame';\`

## Quick start

A program for Node that gets a result. \`load()\` reads the module. \`m.f64\` calls in double precision (f64). The call \`fefUniform(10, 4)\` gives the end forces of a beam of length 4 with an even load of 10 for each length.

\`\`\`js
${jsQuick1}
\`\`\`

\`\`\`text
${jsQ1}
\`\`\`

A program that shows an error. A length of -4 is not valid, so the call throws \`FrameError\`.

\`\`\`js
${jsQuick2}
\`\`\`

\`\`\`text
${jsQ2}
\`\`\`

In a browser, call \`load()\` with no argument. It fetches \`ricemath_frame_wasm.wasm\` from the place next to \`frame.js\`. A bundler can move the \`.wasm\` file. Then load the file yourself and pass the bytes to \`load(bytes)\`. The bytes can be an \`ArrayBuffer\` or a typed array. You can also pass a \`WebAssembly.Module\`.

\`\`\`js
import { load } from '@ricemath/frame';

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const m = await load(bytes);
\`\`\`

Examples in the function sections use the variable \`m\` from \`const m = await load();\`.

## Functions

\`load()\` gives an object with \`version\`, \`exports\`, \`functionNames\`, \`f64\` and \`f32\`. Each of \`f64\` and \`f32\` has all the functions below. \`call(name, args)\` calls a function by its name, with a list of arguments. A list argument is spread into the argument list. A list result is a \`Float64Array\`. A solve gives a frozen object \`{ disp, react }\`; \`frameSolvePDelta\` adds \`axial\` and \`iterations\`. The TypeScript types are \`Arg\`, \`SolveResult\`, \`PDeltaResult\`, \`Functions\` and \`Module\`.

| Function | What it does |
| --- | --- |
${idx('js')}

These functions are in the package too. They take the same kind of arguments. Each one is a variant of a function above: \`frameLocalGeometricStiffness\`, \`frameGlobalGeometricStiffness\` (geometric stiffness of a member under axial force), \`timoshenkoLocalStiffness\`, \`timoshenkoGlobalStiffness\` (stiffness with shear deformation), \`springLocalStiffness\`, \`springFixedEnd\` (member with end springs), \`sectionForcesPoint\`, \`sectionForcesLinear\`, \`sectionForcesCouple\`, \`sectionDeflectionPoint\`, \`sectionDeflectionLinear\`, \`sectionDeflectionCouple\` (section results for other loads), \`ldltSolve\`, \`checkSlices\`, \`trussSolveImposed\`, \`barForcesImposed\`, \`frameSolveWithAxial\`, \`frameSolvePDelta\` and \`frameSolvePrescribed\`. The argument order is in \`wasm/js/frame.d.ts\` and in the table of [docs/wasm.md](${B}docs/wasm.md).

${ORDER.map((n) => section(n, 'js')).join('\n')}
## Errors

A non-zero status throws \`FrameError\`. It has these members:

- \`status\`: the number of the C library (for example 513).
- \`code\`: the name of the kind (\`invalid_input\`, \`unstable\`, \`no_value\`, \`null_pointer\`, \`panic\`, \`unknown_error\`).
- \`input\`: the name of the field that has the fault.
- \`reason\`: a short text of the cause.

The module \`STATUS\` holds the kinds: \`OK\` 0, \`INVALID_INPUT\` 1, \`UNSTABLE\` 2, \`NO_VALUE\` 3, \`NULL_POINTER\` 4, \`PANIC\` 5, \`UNKNOWN_ERROR\` 6 and \`BAD_CALL\` 100. \`BAD_CALL\` means a wrong argument count or an unknown function name. A panic in the module is a \`WebAssembly.RuntimeError\`, not a \`FrameError\`. A status above 255 holds the kind in its low 8 bits, and the position of the wrong argument counted from 1 in the rest. For example, 513 is kind 1 at argument 2.

## Number types

- All numbers are \`number\` values (f64) in JavaScript. The package does not convert units: use one consistent set of units.
- \`m.f32\` rounds each number to f32 before the call. The result is widened to f64.
- A count is a whole number from 0 to 2^53. A list has at most 16777216 values.
- Matrices are row-major lists. A node has \`[x, y, rotation]\` for a frame, or \`[x, y]\` for a truss. X goes right, Y goes up, and a counterclockwise rotation is positive.
- Arguments: \`number\` or an array-like of numbers (\`Arg\`). Results: \`Float64Array\`, or an object of \`Float64Array\` for a solve.

## Accuracy

${accuracy}

## Release notes

Newest first. The full list is in [CHANGELOG.md](${B}CHANGELOG.md).

### 0.1.1 (2026-12-10)

- First release of the npm package \`@ricemath/frame\`: a WebAssembly module with a JavaScript and TypeScript wrapper.
- Every function works in \`f64\` and \`f32\`, and gives the same bits as the native build.

## Help

Open an issue at https://github.com/ricemath/ricemath-frame/issues for a question or a fault.

## Technical notes

- How the binding is made, the call numbers of the module and the build steps are in [docs/wasm.md](${B}docs/wasm.md).
- The package has the files \`frame.js\`, \`frame.d.ts\`, \`package.json\` and \`ricemath_frame_wasm.wasm\`. The licence files are in the package.

${footer}
`;

// ---------- C page ----------
const oldC = execFileSync('git', ['show', 'HEAD:docs/c-api.md'], { encoding: 'utf8' });
const cut = (a, b) => oldC.slice(oldC.indexOf(a), b ? oldC.indexOf(b) : undefined).trim();
const buildPart = cut('## Build and link', '## Names, arrays and signs');
const namesPart = cut('## Names, arrays and signs', '## Models and buffer lengths').replace('## Names, arrays and signs', '### Names, arrays and signs');
const modelsPart = cut('## Models and buffer lengths', '## Functions by module').replace('## Models and buffer lengths', '### Models and buffer lengths');
const statusPart = cut('## Status codes and error details', '## Output, pointer, panic and thread rules').replace('## Status codes and error details', '');
const rulesPart = cut('## Output, pointer, panic and thread rules', '## Example').replace('## Output, pointer, panic and thread rules', '### Memory, pointers and threads');
const examplePart = cut('## Example');
const cQuick1 = `#include "ricemath_frame.h"
#include <stdio.h>

int main(void) {
    double out[6];
    int32_t status = rm_frame_fef_uniform(10.0, 4.0, out, NULL);
    printf("status %d\\n", (int)status);
    for (int k = 0; k < 6; k++) printf(k ? " %.15g" : "%.15g", out[k]);
    printf("\\n");
    printf("version %s\\n", rm_frame_version());
    return 0;
}`;
const cQuick2 = `#include "ricemath_frame.h"
#include <stdio.h>

int main(void) {
    double out[6];
    rm_frame_error_detail detail;
    int32_t status = rm_frame_fef_uniform(10.0, -4.0, out, &detail);
    printf("status %d kind %d (%s)\\n", (int)status, (int)rm_frame_error_kind(status),
           rm_frame_error_kind_name(status));
    printf("field %s: %s\\n", detail.field, detail.reason);
    return 0;
}`;
const cQ1 = runCProgram(cQuick1).trimEnd();
const cQ2 = runCProgram(cQuick2).trimEnd();

const cFile = `# ricemath-frame, for C

${langLine}

${intro}

The C library is a thin layer over the Rust crate. It has no formulas of its own, and every successful result has the same bits as the Rust result. The header \`capi/include/ricemath_frame.h\` also works in C++: it has \`extern "C"\` guards. The library is in this repository and in no package registry.

## Install

Build the library from a checkout of the repository with Cargo (the Rust build tool). You need a Rust toolchain and a C compiler. The commands below are for Linux.

${buildPart.replace('## Build and link\n\n', '').replace(/The header `capi\/include\/ricemath_frame.h` is generated[\s\S]*$/, '').trim()}

- Include line: \`#include "ricemath_frame.h"\` with \`-I capi/include\`.
- Platforms: the commands above are for Linux. The library has no state, so threads can call it at the same time with separate buffers.

## Quick start

A complete program that gets a result: the end forces of a beam of length 4 with an even load of 10 for each length.

\`\`\`c
${cQuick1}
\`\`\`

\`\`\`text
${cQ1}
\`\`\`

A complete program that shows an error. A length of -4 is not valid. The function returns a code. The error detail has the name of the field and the reason.

\`\`\`c
${cQuick2}
\`\`\`

\`\`\`text
${cQ2}
\`\`\`

The examples in the function sections are parts of programs. Each part sits in a block with the lines \`#include "ricemath_frame.h"\` and \`#include <stdio.h>\` above it, and it runs inside \`main\`.

## Functions

Every function name has the prefix \`rm_frame_\`. In the sections below, the header \`ricemath_frame.h\` is the source of each declaration. Each fallible function returns an \`int32_t\` status and takes a \`rm_frame_error_detail *detail\` as its last argument. The name of the section is the name without the prefix.

| Function | What it does |
| --- | --- |
${idx('c')}

These functions are in the header too. Each one is a variant of a function above: \`frame_local_geometric_stiffness\`, \`frame_global_geometric_stiffness\`, \`timoshenko_local_stiffness\`, \`timoshenko_global_stiffness\`, \`spring_local_stiffness\`, \`spring_fixed_end\`, \`section_forces_point\`, \`section_forces_linear\`, \`section_forces_couple\`, \`section_deflection_point\`, \`section_deflection_linear\`, \`section_deflection_couple\`, \`ldlt_solve\`, \`check_slices\`, \`truss_check\`, \`frame_check\`, \`truss_solve_imposed\`, \`bar_forces_imposed\`, \`frame_solve_with_axial\`, \`frame_solve_prescribed\` and \`frame_solve_p_delta\`. Their arguments are in the header and in the table of the Technical notes.

${ORDER.map((n) => section(n, 'c')).join('\n')}
## Errors

${statusPart}

## Number types

C types: \`double\` (f64) in the plain functions, \`float\` (f32) in the \`_f32\` functions; \`size_t\` for counts and indices (from 0); \`int32_t\` for flags, release codes and status.

${namesPart.replace('### Names, arrays and signs\n\n', '')}

${modelsPart}

${rulesPart}

## Accuracy

${accuracy}

## Release notes

Newest first. The full list is in [CHANGELOG.md](${B}CHANGELOG.md).

### Unreleased

- C library: static, shared and \`no_std\` static library, with a generated header. Every function works in \`f64\` and \`f32\`, and the models are C structs. It is in this repository and in no package registry. Build it from a checkout.

## Help

Open an issue at https://github.com/ricemath/ricemath-frame/issues for a question or a fault.

## Technical notes

Firmware: build the \`no_std\` static library with the target installed:

\`\`\`sh
cargo rustc --release -p ricemath-frame-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
\`\`\`

It contains a panic handler, so firmware links one Rust static library only. Model checks, solves and force recovery are absent without \`std\`: they copy C models into Rust elements. Element, load, section, release, linear algebra and work-length functions remain available. The header declares the full host API; do not call the absent model functions from firmware.

The header \`capi/include/ricemath_frame.h\` is generated, not hand edited:

\`\`\`sh
python3 -I tools/gen_capi.py
\`\`\`

${cut('## Functions by module', '## Status codes and error details').replace('## Functions by module', '### Arguments of every function')}

${examplePart}

${footer}
`;

writeFileSync('wasm/js/README.md', jsFile);
writeFileSync('docs/c-api.md', cFile);
console.log('written', jsFile.length, cFile.length);
