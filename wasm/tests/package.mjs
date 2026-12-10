// Given the npm pack tarball of wasm/js/, an install of it must load the packaged module with load()
// and with load(bytes), and give the bits of the recorded fixture results.
// Run after wasm/build-npm.sh: node --test wasm/tests/package.mjs
// Fixture results: RICEMATH_FRAME_RESULTS, else target/wasm/fixture_results.tsv, else the generator.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const WASM = 'ricemath_frame_wasm.wasm';
/** @type {string} */ let tmp;
/** @type {{files: string[], tarball: string, installed: string}} */ let packed;

const view = new DataView(new ArrayBuffer(8));
const bits = (v) => { view.setFloat64(0, v); return view.getBigUint64(0).toString(16).padStart(16, '0'); };
const number = (hex) => { view.setBigUint64(0, BigInt(`0x${hex}`)); return view.getFloat64(0); };

async function fixtureRow() {
  const path = process.env.RICEMATH_FRAME_RESULTS ?? join(root, 'target/wasm/fixture_results.tsv');
  const text = existsSync(path)
    ? await readFile(path, 'utf8')
    : execFileSync('cargo', ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-frame-wasm', '--example', 'fixture_results'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
  for (const line of text.split('\n')) {
    const [tag, type, fn, , args, want, status] = line.split('\t');
    if (tag === 'R' && type === 'f64' && status === '0' && want !== '-') return { fn: Number(fn), args, want };
  }
  throw new Error('no f64 fixture row with status 0');
}

before(async () => {
  for (const f of [WASM, 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(pkgDir, f)), `wasm/js/${f} is missing: run wasm/build-npm.sh`);
  }
  tmp = await mkdtemp(join(tmpdir(), 'ricemath-frame-npm-'));
  const out = execFileSync('npm', ['pack', '--json', '--pack-destination', tmp], { cwd: pkgDir, encoding: 'utf8' });
  const [info] = JSON.parse(out);
  const tarball = join(tmp, info.filename);
  const app = join(tmp, 'app');
  await mkdir(app);
  await writeFile(join(app, 'package.json'), '{"name":"app","private":true}\n');
  execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', tarball], { cwd: app, stdio: 'ignore' });
  packed = { files: info.files.map((f) => f.path).sort(), tarball, installed: app };
});

after(async () => { if (tmp) await rm(tmp, { recursive: true, force: true }); });

test('package.json: no private key, version of the root Cargo.toml, files list', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const version = cargo.match(/^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m)?.[1];
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, '@ricemath/frame');
  assert.equal(pkg.version, version);
  assert.deepEqual([...pkg.files].sort(), ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'frame.d.ts', 'frame.js', WASM]);
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
});

// Repository fields: the npm page links to the repository of the root Cargo.toml.
test('package.json repository fields match the root Cargo.toml repository', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const repository = cargo.match(/^repository\s*=\s*"([^"]+)"/m)?.[1];
  assert.ok(repository, 'Cargo.toml repository is missing');
  assert.equal(pkg.repository?.url, `git+${repository}.git`, 'package.json field repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'package.json field repository.directory must be "wasm/js"');
  assert.ok(String(pkg.homepage).startsWith(repository), 'package.json field homepage must start with the Cargo.toml repository');
  assert.ok(String(pkg.bugs?.url).startsWith(repository), 'package.json field bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'package.json field keywords must be a non-empty list');
});

test('package.json version equals the root Cargo.toml version', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const version = cargo.match(/^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m)?.[1];
  assert.equal(pkg.version, version, 'package.json field version must equal the Cargo.toml version');
});

test('no file of the packed tarball contains the text ricemath-frame-rust', async () => {
  const extracted = join(tmp, 'extracted');
  await mkdir(extracted);
  execFileSync('tar', ['-xzf', packed.tarball, '-C', extracted]);
  for (const f of packed.files) {
    const text = await readFile(join(extracted, 'package', f), 'utf8').catch(() => '');
    assert.ok(!text.includes('ricemath-frame-rust'), `tarball file ${f} contains the text ricemath-frame-rust`);
  }
});

test('tarball lists the .wasm file and no file outside the files list', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  assert.ok(packed.files.includes(WASM));
  assert.deepEqual(packed.files, [...pkg.files, 'package.json'].sort());
  const local = await readFile(join(pkgDir, WASM));
  const installed = await readFile(join(packed.installed, 'node_modules/@ricemath/frame', WASM));
  assert.ok(local.equals(installed), 'installed .wasm equals wasm/js/.wasm');
});

test('installed package: load() and load(bytes) give the recorded fixture bits', async () => {
  const require = createRequire(join(packed.installed, 'index.js'));
  const entry = require.resolve('@ricemath/frame');
  assert.ok(entry.startsWith(join(packed.installed, 'node_modules')), entry);
  const { load } = await import(pathToFileURL(entry).href);
  const row = await fixtureRow();
  const args = row.args === '-' ? [] : row.args.split(',').map(number);
  const bytes = await readFile(join(packed.installed, 'node_modules/@ricemath/frame', WASM));
  for (const m of [await load(), await load(bytes)]) {
    const name = m.functionNames[row.fn];
    assert.ok(name, `function ${row.fn}`);
    assert.equal(Array.from(m.f64.call(name, args), bits).join(','), row.want, name);
  }
});
