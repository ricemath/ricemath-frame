// Given wasm/js/README.md, every example block that is followed by a text block must run on the built module
// and print exactly that text; each documented function has its own section with all parts; the sections are in
// order; every link is https:// or a # link inside the page.
// Run after the WebAssembly build step of tools/gate.sh: node --test wasm/tests/readme.mjs
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const readmePath = join(root, 'wasm/js/README.md');
const WASM = 'ricemath_frame_wasm.wasm';
const SECTIONS = ['# @ricemath/frame, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Numbers with an uncertainty', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
const PARTS = ['**In plain words:**', '- **Call:**', '- **Inputs:**', '- **Result:**', '- **Errors:**', '- **Example:**', '- **Method:**'];

/** Heading lines of one level outside code fences. */
function headings(text, prefix) {
  let fence = false;
  const out = [];
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) fence = !fence;
    else if (!fence && line.startsWith(prefix)) out.push(line.trimEnd());
  }
  return out;
}

/** Pairs of a js block and the text block that follows it. */
function examples(text) {
  const blocks = [...text.matchAll(/```(\w+)\n([\s\S]*?)```(?=\n|$)/g)].map((m) => ({ lang: m[1], body: m[2], end: m.index + m[0].length, start: m.index }));
  const pairs = [];
  blocks.forEach((b, i) => {
    const next = blocks[i + 1];
    if (b.lang === 'js' && next && next.lang === 'text' && text.slice(b.end, next.start).trim() === '') {
      pairs.push({ code: b.body, expected: next.body.trimEnd() });
    }
  });
  return pairs;
}

function wasmPath() {
  const wasm = [join(root, 'target/wasm', WASM), join(root, 'wasm/js', WASM)].find((p) => existsSync(p));
  assert.ok(wasm, `${WASM} is missing: run the WebAssembly build step of tools/gate.sh`);
  return wasm;
}

/** Install the package files into a temporary folder, run the script there, return its output. */
async function runInPackage(files) {
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-frame-readme-'));
  try {
    const pkg = join(tmp, 'node_modules/@ricemath/frame');
    await mkdir(pkg, { recursive: true });
    await copyFile(join(root, 'wasm/js/package.json'), join(pkg, 'package.json'));
    await copyFile(join(root, 'wasm/js/frame.js'), join(pkg, 'frame.js'));
    await copyFile(wasmPath(), join(pkg, WASM));
    const out = [];
    for (const [name, code] of Object.entries(files)) {
      await writeFile(join(tmp, name), code);
      out.push(execFileSync('node', [name], { cwd: tmp, encoding: 'utf8' }));
    }
    return out;
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
}

test('README: each example prints the text block after it', async () => {
  const text = await readFile(readmePath, 'utf8');
  const all = examples(text);
  assert.ok(all.length >= 24, `expected at least 24 examples, found ${all.length}`);
  const programs = all.filter((e) => e.code.startsWith('import '));
  const snippets = all.filter((e) => !e.code.startsWith('import '));
  assert.ok(programs.length >= 2, 'the quick start needs two complete programs');
  const outs = await runInPackage(Object.fromEntries(programs.map((e, i) => [`program${i}.mjs`, e.code])));
  programs.forEach((e, i) => assert.equal(outs[i].trimEnd(), e.expected, `program ${i + 1}`));
  const body = snippets.map((e, i) => `{\n${e.code}\n}\nconsole.log('@@${i}');`).join('\n');
  const script = `import { load, FrameError } from '@ricemath/frame';\nconst m = await load();\n${body}\n`;
  const [out] = await runInPackage({ 'snippets.mjs': script });
  const parts = out.split(/@@\d+\n/);
  snippets.forEach((e, i) => assert.equal(parts[i].trimEnd(), e.expected, `example ${i + 1}:\n${e.code}`));
});

test('README: sections are in the order of the row', async () => {
  const text = await readFile(readmePath, 'utf8');
  assert.deepEqual(headings(text, '#').filter((h) => !h.startsWith('###')), SECTIONS);
});

test('README: each function has its own section with all parts', async () => {
  const text = await readFile(readmePath, 'utf8');
  const functions = text.split('\n## Errors')[0].split('\n## Functions')[1];
  const sections = functions.split('\n### ').slice(1);
  assert.ok(sections.length >= 22, `expected at least 22 function sections, found ${sections.length}`);
  for (const s of sections) {
    for (const part of PARTS) assert.ok(s.includes(part), `section ${s.split('\n')[0]} has no ${part}`);
  }
  const dts = await readFile(join(root, 'wasm/js/frame.d.ts'), 'utf8');
  const names = [...dts.matchAll(/^ {2}(\w+): (?:U?List|Solve)/gm)].map((m) => m[1]);
  assert.ok(names.length > 30, 'the type file lists the functions');
  for (const n of names) assert.ok(text.includes(`\`${n}\``), `function ${n} is not on the page`);
});

test('README: every link is https:// or a # link; no line names ricemath-frame-rust', async () => {
  const lines = (await readFile(readmePath, 'utf8')).split('\n');
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-frame-rust'), `wasm/js/README.md line ${i + 1} names ricemath-frame-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `wasm/js/README.md line ${i + 1}: link ${m[1]} is not absolute`);
    }
    for (const m of line.matchAll(/\b(?:https?|ftp):\/\/\S+/g)) {
      assert.ok(m[0].startsWith('https://'), `wasm/js/README.md line ${i + 1}: link ${m[0]} does not start with https://`);
    }
  });
});
