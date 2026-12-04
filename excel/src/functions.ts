import { FrameError, STATUS } from "../../wasm/js/frame.js";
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

function integer(value: number, name: string, max = Number.MAX_SAFE_INTEGER): number {
  if (!Number.isSafeInteger(value) || value < 0 || value > max)
    throw new FrameError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      "must be an integer in range",
    );
  return value;
}
function column(values: Float64Array): number[][] {
  return Array.from(values, (v): number[] => [v]);
}

/**
 * Global geometric stiffness.
 * @customfunction FRAME_GLOBAL_GEOMETRIC_STIFFNESS
 * @param n Axial force (force), finite, positive in tension.
 * @param start Start [x, y] (length), finite, read row by row.
 * @param end End [x, y] (length), finite and distinct from start, read row by row.
 * @returns Entries as a column (force/length, force, force times length), consistent units.
 */
export function frame_global_geometric_stiffness(
  n: number,
  start: number[][],
  end: number[][],
): number[][] {
  return call(() =>
    column(engine().f64.frameGlobalGeometricStiffness(n, start.flat(), end.flat())),
  );
}

/**
 * Uniform transverse fixed-end forces.
 * @customfunction FEF_UNIFORM
 * @param w Local transverse load (force/length), finite.
 * @param l Length (length units), finite and positive.
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
 */
export function fef_uniform(w: number, l: number): number[][] {
  return call(() => column(engine().f64.fefUniform(w, l)));
}

/**
 * Partial uniform transverse fixed-end forces.
 * @customfunction FEF_PARTIAL_UNIFORM
 * @param w Local transverse load (force/length), finite.
 * @param a Start distance (length), finite in [0,l].
 * @param b End distance (length), finite in (a,l].
 * @param l Length (length units), finite and positive.
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
 */
export function fef_partial_uniform(w: number, a: number, b: number, l: number): number[][] {
  return call(() => column(engine().f64.fefPartialUniform(w, a, b, l)));
}

/**
 * Transverse point fixed-end forces.
 * @customfunction FEF_POINT
 * @param p Local transverse force (force), finite.
 * @param a Distance (length), finite in [0,l].
 * @param l Length (length units), finite and positive.
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
 */
export function fef_point(p: number, a: number, l: number): number[][] {
  return call(() => column(engine().f64.fefPoint(p, a, l)));
}

/**
 * Counterclockwise couple fixed-end forces.
 * @customfunction FEF_COUPLE
 * @param m Couple (force times length), finite.
 * @param a Distance (length), finite in [0,l].
 * @param l Length (length units), finite and positive.
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
 */
export function fef_couple(m: number, a: number, l: number): number[][] {
  return call(() => column(engine().f64.fefCouple(m, a, l)));
}

/**
 * Solve a symmetric positive definite system.
 * @customfunction LDLT_SOLVE
 * @param a Row-major matrix range, at least n² values; lower triangle read; units consistent with Ax=b.
 * @param b Right-hand side range, n values; units consistent with Ax=b.
 * @returns Solution x as a column, units consistent with Ax=b.
 */
export function ldlt_solve(a: number[][], b: number[][]): number[][] {
  return call(() => column(engine().f64.ldltSolve(a.flat().length, a.flat(), b.flat())));
}

/**
 * Workspace length for n degrees of freedom.
 * @customfunction WORK_LEN
 * @param n Unitless count, integer from 0 to 65535; result must fit 32 bits.
 * @returns Workspace value count (unitless integer).
 */
export function work_len(n: number): number {
  return call(() => engine().f64.workLen(integer(n, "n", 65535))[0]!);
}

/**
 * Check solver buffer lengths.
 * @customfunction CHECK_SLICES
 * @param n Unitless degree-of-freedom count, safe nonnegative integer.
 * @param work Workspace range, at least n(n+1) values; consistent units.
 * @param disp Displacement range, n values (length, radians).
 * @param react Reaction range, n values (force, force times length).
 * @returns TRUE when buffer lengths match (unitless).
 */
export function check_slices(
  n: number,
  work: number[][],
  disp: number[][],
  react: number[][],
): boolean {
  return call(
    () => (
      engine().f64.checkSlices(
        integer(n, "n"),
        work.flat().length,
        disp.flat().length,
        work.flat(),
        disp.flat(),
        react.flat(),
      ),
      true
    ),
  );
}

/**
 * Rotate global distributed load into local axes.
 * @customfunction LOCAL_LOAD
 * @param qx Global X load (force/member length), finite.
 * @param qy Global Y load (force/member length), finite.
 * @param start Start [x, y] (length), finite, read row by row.
 * @param end End [x, y] (length), finite and distinct from start, read row by row.
 * @returns One row [wx, wy] (force/member length).
 */
export function local_load(qx: number, qy: number, start: number[][], end: number[][]): number[][] {
  return call(() => [Array.from(engine().f64.localLoad(qx, qy, start.flat(), end.flat()))]);
}

/**
 * Project vertical distributed load into local axes.
 * @customfunction PROJECTED_LOAD
 * @param qy Vertical load (force/horizontal length), finite.
 * @param start Start [x, y] (length), finite, read row by row.
 * @param end End [x, y] (length), finite and distinct from start, read row by row.
 * @returns One row [wx, wy] (force/member length).
 */
export function projected_load(qy: number, start: number[][], end: number[][]): number[][] {
  return call(() => [Array.from(engine().f64.projectedLoad(qy, start.flat(), end.flat()))]);
}

/**
 * Local stiffness with end hinges.
 * @customfunction RELEASED_LOCAL_STIFFNESS
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param a Area (length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param l Length (length units), finite and positive.
 * @param release Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both.
 * @returns Entries as a column (force/length, force, force times length), consistent units.
 */
export function released_local_stiffness(
  e: number,
  a: number,
  i: number,
  l: number,
  release: number,
): number[][] {
  return call(() =>
    column(engine().f64.releasedLocalStiffness(e, a, i, l, integer(release, "release", 3))),
  );
}

/**
 * Local stiffness including shear deformation.
 * @customfunction TIMOSHENKO_LOCAL_STIFFNESS
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param g Shear modulus (force/length²), finite and positive.
 * @param a Area (length²), finite and positive.
 * @param a_shear Shear area (length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param l Length (length units), finite and positive.
 * @returns Entries as a column (force/length, force, force times length), consistent units.
 */
export function timoshenko_local_stiffness(
  e: number,
  g: number,
  a: number,
  a_shear: number,
  i: number,
  l: number,
): number[][] {
  return call(() => column(engine().f64.timoshenkoLocalStiffness(e, g, a, a_shear, i, l)));
}

/**
 * Global stiffness including shear deformation.
 * @customfunction TIMOSHENKO_GLOBAL_STIFFNESS
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param g Shear modulus (force/length²), finite and positive.
 * @param a Area (length²), finite and positive.
 * @param a_shear Shear area (length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param start Start [x, y] (length), finite, read row by row.
 * @param end End [x, y] (length), finite and distinct from start, read row by row.
 * @returns Entries as a column (force/length, force, force times length), consistent units.
 */
export function timoshenko_global_stiffness(
  e: number,
  g: number,
  a: number,
  a_shear: number,
  i: number,
  start: number[][],
  end: number[][],
): number[][] {
  return call(() =>
    column(engine().f64.timoshenkoGlobalStiffness(e, g, a, a_shear, i, start.flat(), end.flat())),
  );
}

/**
 * Condense fixed-end forces for hinges.
 * @customfunction RELEASED_FIXED_END
 * @param l Length (length units), finite and positive.
 * @param fef Six finite local entries [N1,V1,M1,N2,V2,M2] (force, force times length).
 * @param release Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both.
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
 */
export function released_fixed_end(l: number, fef: number[][], release: number): number[][] {
  return call(() =>
    column(engine().f64.releasedFixedEnd(l, fef.flat(), integer(release, "release", 3))),
  );
}

/**
 * Local stiffness with rotational springs.
 * @customfunction SPRING_LOCAL_STIFFNESS
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param a Area (length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param l Length (length units), finite and positive.
 * @param k1 Start rotational stiffness (force times length), finite and nonnegative.
 * @param k2 End rotational stiffness (force times length), finite and nonnegative.
 * @returns Entries as a column (force/length, force, force times length), consistent units.
 */
export function spring_local_stiffness(
  e: number,
  a: number,
  i: number,
  l: number,
  k1: number,
  k2: number,
): number[][] {
  return call(() => column(engine().f64.springLocalStiffness(e, a, i, l, k1, k2)));
}

/**
 * Condense fixed-end forces for rotational springs.
 * @customfunction SPRING_FIXED_END
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param l Length (length units), finite and positive.
 * @param k1 Start rotational stiffness (force times length), finite and nonnegative.
 * @param k2 End rotational stiffness (force times length), finite and nonnegative.
 * @param fef Six finite local entries [N1,V1,M1,N2,V2,M2] (force, force times length).
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
 */
export function spring_fixed_end(
  e: number,
  i: number,
  l: number,
  k1: number,
  k2: number,
  fef: number[][],
): number[][] {
  return call(() => column(engine().f64.springFixedEnd(e, i, l, k1, k2, fef.flat())));
}

/**
 * Solve frame displacements and reactions.
 * @customfunction FRAME_SOLVE
 * @param frame Count-led frame range: five counts; node, member, support, load, member-load rows; consistent units.
 * @param work Workspace range, at least n(n+1) values; consistent units.
 * @param disp Displacement range, n values (length, radians).
 * @param react Reaction range, n values (force, force times length).
 * @returns One row: disp (length, radians), then react (force, force times length).
 */
export function frame_solve(
  frame: number[][],
  work: number[][],
  disp: number[][],
  react: number[][],
): number[][] {
  return call(() => {
    const result = engine().f64.frameSolve(frame.flat());
    check_slices(result.disp.length, work, disp, react);
    return [[...result.disp, ...result.react]];
  });
}

/**
 * Recover local member end forces.
 * @customfunction MEMBER_END_FORCES
 * @param frame Count-led frame range: five counts; node, member, support, load, member-load rows; consistent units.
 * @param disp Displacement range, n values (length, radians).
 * @param out Output range, six values per member (force, force times length).
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2].
 */
export function member_end_forces(
  frame: number[][],
  disp: number[][],
  out: number[][],
): number[][] {
  return call(() => {
    const result = engine().f64.memberEndForces(frame.flat(), disp.flat());
    if (out.flat().length !== result.length)
      throw new FrameError(
        STATUS.INVALID_INPUT,
        "invalid_input",
        "out",
        "must hold six values per member",
      );
    return column(result);
  });
}

/**
 * Solve a frame with prescribed geometric stiffness.
 * @customfunction FRAME_SOLVE_WITH_AXIAL
 * @param frame Count-led frame range: five counts; node, member, support, load, member-load rows; consistent units.
 * @param axial One finite tension-positive axial force per member (force).
 * @param work Workspace range, at least n(n+1) values; consistent units.
 * @param disp Displacement range, n values (length, radians).
 * @param react Reaction range, n values (force, force times length).
 * @returns One row: disp (length, radians), then react (force, force times length).
 */
export function frame_solve_with_axial(
  frame: number[][],
  axial: number[][],
  work: number[][],
  disp: number[][],
  react: number[][],
): number[][] {
  return call(() => {
    const result = engine().f64.frameSolveWithAxial(frame.flat(), axial.flat());
    check_slices(result.disp.length, work, disp, react);
    return [[...result.disp, ...result.react]];
  });
}
