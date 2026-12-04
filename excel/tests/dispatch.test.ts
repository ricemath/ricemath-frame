import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import type { Dirent } from "node:fs";
import { resolve } from "node:path";
import { test } from "node:test";
import { FrameError, load, STATUS } from "../../wasm/js/frame.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  frame_local_stiffness,
  frame_global_stiffness,
  truss_global_stiffness,
  frame_local_geometric_stiffness,
} from "../src/functions.ts";

await test("Given no engine, when read, then initialization is required", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env.RICEMATH_FRAME_WASM;
assert.ok(path, "RICEMATH_FRAME_WASM must name the wasm target");
const module = await load(await readFile(path));
setEngine(module);

await test("Given wasm, when stiffness functions run, then every result bit matches", (): void => {
  const start = [[1, 2]];
  const end = [[4], [6]];
  const pairs = [
    [frame_local_stiffness(200, 3, 4, 5), module.f64.frameLocalStiffness(200, 3, 4, 5)],
    [
      frame_global_stiffness(200, 3, 4, start, end),
      module.f64.frameGlobalStiffness(200, 3, 4, [1, 2], [4, 6]),
    ],
    [
      truss_global_stiffness(200, 3, start, end),
      module.f64.trussGlobalStiffness(200, 3, [1, 2], [4, 6]),
    ],
    [frame_local_geometric_stiffness(-10, 5), module.f64.frameLocalGeometricStiffness(-10, 5)],
  ] as const;
  for (const [actual, expected] of pairs) {
    const values = new Float64Array(actual.flat());
    assert.deepEqual(new Uint8Array(values.buffer), new Uint8Array(expected.buffer));
    assert.equal(actual.length, expected.length);
    assert.ok(actual.every((row: number[]): boolean => row.length === 1));
  }
});

await test("Given invalid input, when dispatched, then NUM names the input", (): void => {
  assert.throws((): unknown => frame_local_stiffness(0, 3, 4, 5), /#NUM!.*e/);
  assert.throws((): unknown => truss_global_stiffness(200, 3, [[0, 0]], [[0, 0]]), /#NUM!.*end/);
});

await test("Given FrameError kinds, when caught, then Excel codes are passed", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const [status, code] of [
    [STATUS.INVALID_INPUT, "#NUM!"],
    [STATUS.NO_VALUE, "#NUM!"],
    [STATUS.UNSTABLE, "#VALUE!"],
    [STATUS.BAD_CALL, "#VALUE!"],
  ] as const) {
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new FrameError(status + 256, "kind", "input", "reason");
        }),
      new RegExp(`${code.replace(/[!*]/g, "\\$&")}.*input`),
    );
  }
  const original = new Error("original");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  assert.equal(
    call((): number => 7),
    7,
  );
});

await test("Given bad gate inputs, when checked, then reject", async (): Promise<void> => {
  const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
  const prerequisites = gate.slice(gate.indexOf("fail()"), gate.indexOf("cargo fmt --version"));
  const snapshot = async (): Promise<string[]> => {
    const entries = await readdir(new URL("../", import.meta.url), {
      recursive: true,
      withFileTypes: true,
    });
    return Promise.all(
      entries
        .filter((entry: Dirent): boolean => entry.isFile())
        .map(async (entry: Dirent): Promise<string> => {
          const name = resolve(entry.parentPath, entry.name);
          return `${name}:${(await readFile(name)).toString("base64")}`;
        }),
    );
  };
  const before = await snapshot();
  for (const tool of ["tsc", "eslint"]) {
    const shell = `command() { if [ "$2" = "${tool}" ]; then return 1; fi; builtin command "$@"; };\n`;
    const rejected = spawnSync("bash", ["-eu", "-c", shell + prerequisites], {
      encoding: "utf8",
    });
    assert.equal(rejected.status, 1, rejected.stderr);
    assert.match(rejected.stderr, new RegExp(`required tool ${tool} is not installed`));
    assert.doesNotMatch(rejected.stdout + rejected.stderr, /SKIPPED|GATE GREEN/);
  }
  assert.deepEqual(await snapshot(), before);
  const block = gate.slice(gate.indexOf('step "Excel: eslint'));
  const guard = block.slice(block.indexOf("while IFS="), block.indexOf("eslint --config"));
  const scan = 'IFS= read -r comment; exec 3<<<"$comment"; find() { echo /dev/fd/3; };\n' + guard;
  const prefix = "// eslint-";
  for (const comment of [
    "disable",
    "disable-next-line no-console",
    "disable-next-line -- reason",
  ]) {
    const result = spawnSync("bash", ["-eu", "-c", scan], {
      input: prefix + comment + "\n",
      encoding: "utf8",
    });
    assert.notEqual(result.status, 0);
    assert.match(result.stdout, /\/dev\/fd\/3:1: lint exception/);
  }
  const valid = spawnSync("bash", ["-eu", "-c", scan], {
    input: prefix + "disable-next-line no-console -- caller requires output\n",
    encoding: "utf8",
  });
  assert.equal(valid.status, 0, valid.stdout);
});
