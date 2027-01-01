import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/frame.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, records, fixtureRows } from "./lib/fixtures.ts";

const results = process.env.RICEMATH_FRAME_RESULTS;
assert.ok(results, "RICEMATH_FRAME_RESULTS must name the native results file");
const wasm = process.env.RICEMATH_FRAME_WASM;
assert.ok(wasm, "RICEMATH_FRAME_WASM must name the wasm target");
const module = await load(await readFile(wasm));
setEngine(module);
type Argument = number | number[][];
type Bound = (...args: Argument[]) => number | boolean | number[][];
const bound = functions as unknown as Record<string, Bound>;
const range = (a: number[]): number[][] => a.map((v): number[] => [v]);
const zeros = (n: number): number[][] => range(Array<number>(n).fill(0));
function argumentsFor(name: string, a: number[]): Argument[] {
  const at = (i: number): number => a[i] ?? assert.fail("missing argument");
  const layouts: Record<string, number[]> = {
    frame_global_stiffness: [0, 0, 0, 2, 2],
    truss_global_stiffness: [0, 0, 2, 2],
    frame_global_geometric_stiffness: [0, 2, 2],
    local_load: [0, 0, 2, 2],
    projected_load: [0, 2, 2],
    timoshenko_global_stiffness: [0, 0, 0, 0, 0, 2, 2],
    released_fixed_end: [0, 6, 0],
    spring_fixed_end: [0, 0, 0, 0, 0, 6],
    section_forces: [6, 0, 0, 0, 0],
    section_deflection: [6, 0, 0, 0, 0, 0],
    section_forces_point: [6, 0, 0, 0, 0],
    section_forces_linear: [6, 0, 0, 0, 0, 0, 0],
    section_forces_couple: [6, 0, 0, 0, 0],
    section_deflection_point: [6, 0, 0, 0, 0, 0, 0],
    section_deflection_couple: [6, 0, 0, 0, 0, 0, 0],
    section_deflection_linear: [6, 0, 0, 4, 0, 0],
  };
  let pos = 0;
  const layout = layouts[name];
  if (layout)
    return layout.map((width): Argument => {
      const start = pos;
      pos += width || 1;
      return width ? [a.slice(start, pos)] : at(start);
    });
  switch (name) {
    case "ldlt_solve":
      return [range(a.slice(1, 1 + at(0))), range(a.slice(1 + at(0)))];
    case "check_slices":
      return [
        at(0),
        range(a.slice(3, 3 + at(1))),
        range(a.slice(3 + at(1), 3 + at(1) + at(2))),
        range(a.slice(3 + at(1) + at(2))),
      ];
    case "truss_solve":
    case "bar_forces":
    case "truss_solve_imposed":
    case "bar_forces_imposed": {
      const end = 4 + 2 * at(0) + 4 * at(1) + 7 * at(2) + 4 * at(3);
      const model = range(a.slice(0, end)),
        n = 2 * at(0);
      const imposed = name.endsWith("imposed");
      const pos = imposed ? end + 1 + at(end) : end;
      const strain = imposed ? [range(a.slice(end + 1, pos))] : [];
      if (name.startsWith("bar_forces"))
        return [model, ...strain, range(a.slice(pos)), zeros(at(1))];
      return [
        model,
        ...strain,
        ...strain.map((): number[][] => range(a.slice(pos))),
        zeros(n * (n + 1)),
        zeros(n),
        zeros(n),
      ];
    }
    case "frame_solve_p_delta":
    case "frame_solve_prescribed":
    case "frame_solve":
    case "frame_solve_with_axial":
    case "member_end_forces": {
      const end = 5 + 2 * at(0) + 6 * at(1) + 7 * at(2) + 4 * at(3) + 7 * at(4);
      const n = 3 * at(0);
      const model = range(a.slice(0, end));
      if (name === "member_end_forces") return [model, range(a.slice(end)), zeros(6 * at(1))];
      const buffers = [zeros(n * (n + 1)), zeros(n), zeros(n)];
      if (name === "frame_solve_p_delta")
        return [model, at(end), at(end + 1), zeros(at(1)), ...buffers];
      if (name === "frame_solve_prescribed") return [model, range(a.slice(end)), ...buffers];
      return name === "frame_solve"
        ? [model, ...buffers]
        : [model, range(a.slice(end)), ...buffers];
    }
    default:
      return a;
  }
}

await test("Given native records, when bound functions run, then bits and Excel errors match", async (): Promise<void> => {
  requireCoverage(bound);
  const counts = new Map<string, number>();
  let replayed = 0;
  const rows = await records(results);
  for (const [f, id, a, out, status] of rows) {
    const name = module.functionNames[f];
    assert.ok(name);
    const fn = bound[name];
    assert.ok(fn, `missing custom function ${name}`);
    counts.set(name, (counts.get(name) ?? 0) + 1);
    const args = argumentsFor(name, a);
    if (status) {
      const kind = status % 256;
      const code = kind === 1 || kind === 3 ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): unknown => fn(...args),
        (error: unknown): boolean => error instanceof Error && error.message.startsWith(code),
        id,
      );
    } else {
      const value = fn(...args);
      const values =
        typeof value === "number" ? [value] : typeof value === "boolean" ? [] : value.flat();
      const actual = values.map(bits);
      const expected = out.map(bits);
      assert.deepEqual(actual, expected, `${name}: ${id}`);
    }
    replayed++;
  }
  // The frame3d_*, inclined and band functions have no native R records; other tests check them.
  const unrecorded = /^(frame3d_|inclined_|band_|half_bandwidth$)/;
  for (const name of Object.keys(bound).filter((key): boolean => !unrecorded.test(key)))
    assert.ok(counts.get(name), `no R lines replayed for ${name}`);
  assert.equal(replayed, rows.length);
  assert.equal((await fixtureRows(results)).length, rows.length - 3);
  console.log(
    `Excel replayed ${String(replayed)} f64 R lines across ${String(counts.size)} custom functions`,
  );
});

await test("Given frame3d inputs, when bound functions run, then bits match the wasm engine", (): void => {
  const col = (v: number[]): number[][] => range(v);
  const same = (value: number[][], name: string, args: number[]): void => {
    assert.deepEqual(value.flat().map(bits), [...module.f64.call(name, args)].map(bits), name);
  };
  const section = [210e6, 80e6, 0.01, 2e-5, 8e-5, 1e-5] as const;
  const [start, end, up] = [
    [0, 0, 0],
    [1, 2, 3],
    [0, 1, 0],
  ];
  const points = [...start, ...end, ...up];
  same(functions.frame3d_rotation(col(start), col(end), col(up)), "frame3d_rotation", points);
  same(functions.frame3d_local_stiffness(...section, 3), "frame3d_local_stiffness", [
    ...section,
    3,
  ]);
  same(
    functions.frame3d_global_stiffness(...section, col(start), col(end), col(up)),
    "frame3d_global_stiffness",
    [...section, ...points],
  );
  same(
    functions.frame3d_amplify_p_delta_af(2, 100, 400),
    "frame3d_amplify_p_delta_af",
    [2, 100, 400],
  );
  same(
    functions.frame3d_combine(col([2, -1]), col([1, 2, 3, 5])),
    "frame3d_combine",
    [2, 2, 2, -1, 1, 2, 3, 5],
  );
  assert.throws((): unknown => functions.frame3d_local_stiffness(...section, 0), /#NUM!/);
  assert.throws(
    (): unknown => functions.frame3d_rotation(col([0]), col(end), col(up)),
    /#NUM!.*start/,
  );
  assert.throws(
    (): unknown => functions.frame3d_combine(col([1, 1]), col([1, 2, 3])),
    /#NUM!.*cases/,
  );
});

await test("Given integer and buffer edge cases, when called, then Excel errors or TRUE result", (): void => {
  for (const n of [-1, 0.5, Infinity, NaN, 65536])
    assert.throws((): unknown => functions.work_len(n), /#NUM!.*n/);
  for (const r of [-1, 0.5, Infinity, NaN, 4])
    assert.throws(
      (): unknown => functions.released_local_stiffness(1, 1, 1, 1, r),
      /#NUM!.*release/,
    );
  assert.equal(functions.check_slices(0, [], [], []), true);
  assert.throws((): unknown => functions.check_slices(1, [], [[0]], [[0]]), /#NUM!.*work/);
  assert.deepEqual(functions.local_load(2, 3, [[0], [0]], [[1, 0]]), [[2], [3]]);
});

function requireCoverage(candidate: Record<string, Bound>): void {
  // Number suffixes are JavaScript forms; Office custom functions accept numeric cells.
  // The inclined and band functions are C and WebAssembly only; the add-in does not have them.
  const excluded = new Set([
    "call",
    "inclinedRotation",
    "inclinedRestrain",
    "inclinedRestore",
    "halfBandwidth",
    "bandFromDense",
    "bandLdltSolve",
  ]);
  for (const member of Object.keys(module.f64).filter(
    (name): boolean => !excluded.has(name) && !/(?:F32|Ratio)$/.test(name),
  )) {
    const name = member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
    assert.equal(
      typeof candidate[name],
      "function",
      `missing custom function for ${member} (${name})`,
    );
  }
}
await test("Given a missing binding, when coverage runs, then it names the wrapper member", (): void => {
  const candidate = { ...bound, fef_thermal: undefined } as unknown as Record<string, Bound>;
  assert.throws((): void => {
    requireCoverage(candidate);
  }, /fefThermal/);
});
await test("Given wrapper members, when help is read, then each has one custom function ID", async (): Promise<void> => {
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const name of Object.keys(bound)) {
    assert.equal(
      source.match(new RegExp(`@customfunction ${name.toUpperCase()}\\b`, "g"))?.length,
      1,
      name,
    );
  }
});

await test("Given model-check operation names, when dispatched, then the wasm boundary rejects them", (): void => {
  for (const name of ["frame_check", "truss_check"]) {
    assert.throws((): unknown => module.f64.call(name, []), /bad_call/);
  }
});
