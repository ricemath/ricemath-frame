// Given wasm/js/README.md, the first Node example must run on the built module and print the output of its comments;
// the sections must be in order; every link must start with https:// and no line may name ricemath-frame-rust.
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
const SECTIONS = ['# @ricemath/frame', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

/** Heading lines outside code fences. */
function headings(text) {
  let fence = false;
  const out = [];
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) fence = !fence;
    else if (!fence && line.startsWith('#')) out.push(line.trimEnd());
  }
  return out;
}

/** Code and expected output of the first js block after the heading. */
function nodeExample(text) {
  const start = text.indexOf('## Example (Node)\n');
  assert.ok(start >= 0, 'section "## Example (Node)" is missing');
  const m = /```js\n([\s\S]*?)```/.exec(text.slice(start));
  assert.ok(m, 'no js block in the section "## Example (Node)"');
  const code = m[1];
  const expected = code.split('\n').filter((l) => l.startsWith('// ')).map((l) => l.slice(3));
  return { code, expected };
}

test('README: the first Node example prints the output of its comments', async () => {
  const text = await readFile(readmePath, 'utf8');
  const { code, expected } = nodeExample(text);
  assert.ok(expected.length > 0, 'the example has no expected output in comments');
  const wasm = [join(root, 'target/wasm', WASM), join(root, 'wasm/js', WASM)].find((p) => existsSync(p));
  assert.ok(wasm, `${WASM} is missing: run the WebAssembly build step of tools/gate.sh`);
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-frame-readme-'));
  try {
    const pkg = join(tmp, 'node_modules/@ricemath/frame');
    await mkdir(pkg, { recursive: true });
    await copyFile(join(root, 'wasm/js/package.json'), join(pkg, 'package.json'));
    await copyFile(join(root, 'wasm/js/frame.js'), join(pkg, 'frame.js'));
    await copyFile(wasm, join(pkg, WASM));
    await writeFile(join(tmp, 'example.mjs'), code);
    const out = execFileSync('node', ['example.mjs'], { cwd: tmp, encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});

test('README: sections are in the order of the row', async () => {
  const text = await readFile(readmePath, 'utf8');
  assert.deepEqual(headings(text), SECTIONS);
});

test('README: every link starts with https:// and no line names ricemath-frame-rust', async () => {
  const lines = (await readFile(readmePath, 'utf8')).split('\n');
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-frame-rust'), `wasm/js/README.md line ${i + 1} names ricemath-frame-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://'), `wasm/js/README.md line ${i + 1}: link ${m[1]} does not start with https://`);
    }
    for (const m of line.matchAll(/\b(?:https?|ftp):\/\/\S+/g)) {
      assert.ok(m[0].startsWith('https://'), `wasm/js/README.md line ${i + 1}: link ${m[0]} does not start with https://`);
    }
  });
});
