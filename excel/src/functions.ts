import { call, engine } from "./engine.ts";

/**
 * The local stiffness of a plane frame element.
 * @customfunction FRAME_LOCAL_STIFFNESS
 * @param e Elastic modulus (kN/m²), finite and positive.
 * @param a Area (m²), finite and positive.
 * @param i Second moment of area (m⁴), finite and positive.
 * @param l Length (m), finite and positive.
 * @returns Row-major stiffness entries as a column (kN/m, kN, kN m), consistent units.
 */
export function frame_local_stiffness(e: number, a: number, i: number, l: number): number[][] {
  return call(() => Array.from(engine().f64.frameLocalStiffness(e, a, i, l), (v) => [v]));
}

/**
 * The global stiffness of a plane frame element.
 * @customfunction FRAME_GLOBAL_STIFFNESS
 * @param e Elastic modulus (kN/m²), finite and positive.
 * @param a Area (m²), finite and positive.
 * @param i Second moment of area (m⁴), finite and positive.
 * @param start Start coordinates [x, y] (m), finite, read row by row.
 * @param end End coordinates [x, y] (m), finite and distinct from start, read row by row.
 * @returns Row-major stiffness entries as a column (kN/m, kN, kN m), consistent units.
 */
export function frame_global_stiffness(
  e: number,
  a: number,
  i: number,
  start: number[][],
  end: number[][],
): number[][] {
  return call(() =>
    Array.from(engine().f64.frameGlobalStiffness(e, a, i, start.flat(), end.flat()), (v) => [v]),
  );
}

/**
 * The global stiffness of a pinned truss bar.
 * @customfunction TRUSS_GLOBAL_STIFFNESS
 * @param e Elastic modulus (kN/m²), finite and positive.
 * @param a Area (m²), finite and positive.
 * @param start Start coordinates [x, y] (m), finite, read row by row.
 * @param end End coordinates [x, y] (m), finite and distinct from start, read row by row.
 * @returns Row-major stiffness entries as a column (kN/m), consistent units.
 */
export function truss_global_stiffness(
  e: number,
  a: number,
  start: number[][],
  end: number[][],
): number[][] {
  return call(() =>
    Array.from(engine().f64.trussGlobalStiffness(e, a, start.flat(), end.flat()), (v) => [v]),
  );
}

/**
 * The consistent local geometric stiffness of a frame element.
 * @customfunction FRAME_LOCAL_GEOMETRIC_STIFFNESS
 * @param n Axial force (force units), finite, positive in tension.
 * @param l Length (length units), finite and positive.
 * @returns Row-major stiffness entries as a column (force/length, force, force times length).
 */
export function frame_local_geometric_stiffness(n: number, l: number): number[][] {
  return call(() => Array.from(engine().f64.frameLocalGeometricStiffness(n, l), (v) => [v]));
}
