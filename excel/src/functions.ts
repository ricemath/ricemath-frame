import { FrameError, type SolveResult } from "../../wasm/js/frame.js";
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

type R = number[][];
type N = number;
function integer(value: N, name: string, max = Number.MAX_SAFE_INTEGER): number {
  if (!Number.isSafeInteger(value) || value < 0 || value > max)
    throw new FrameError(1, "invalid_input", name, "integer out of range");
  return value;
}
function column(values: Float64Array): R {
  return Array.from(values, (v): number[] => [v]);
}
/** Global geometric stiffness.
 * @customfunction FRAME_GLOBAL_GEOMETRIC_STIFFNESS
 * @param n Axial force (force), finite, positive in tension.
 * @param start Start [x, y] (length), finite, read row by row.
 * @param end End [x, y] (length), finite and distinct from start, read row by row.
 * @returns Entries as a column (force/length, force, force times length), consistent units. */
export function frame_global_geometric_stiffness(n: N, start: R, end: R): R {
  return call(() =>
    column(engine().f64.frameGlobalGeometricStiffness(n, start.flat(), end.flat())),
  );
}
/** Uniform transverse fixed-end forces.
 * @customfunction FEF_UNIFORM
 * @param w Local transverse load (force/length), finite.
 * @param l Length (length units), finite and positive.
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. */
export function fef_uniform(w: N, l: N): R {
  return call(() => column(engine().f64.fefUniform(w, l)));
}
/** Partial uniform transverse fixed-end forces.
 * @customfunction FEF_PARTIAL_UNIFORM
 * @param w Local transverse load (force/length), finite.
 * @param a Start distance (length), finite in [0,l].
 * @param b End distance (length), finite in (a,l].
 * @param l Length (length units), finite and positive.
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. */
export function fef_partial_uniform(w: N, a: N, b: N, l: N): R {
  return call(() => column(engine().f64.fefPartialUniform(w, a, b, l)));
}
/** Transverse point fixed-end forces.
 * @customfunction FEF_POINT
 * @param p Local transverse force (force), finite.
 * @param a Distance (length), finite in [0,l].
 * @param l Length (length units), finite and positive.
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. */
export function fef_point(p: N, a: N, l: N): R {
  return call(() => column(engine().f64.fefPoint(p, a, l)));
}
/** Counterclockwise couple fixed-end forces.
 * @customfunction FEF_COUPLE
 * @param m Couple (force times length), finite.
 * @param a Distance (length), finite in [0,l].
 * @param l Length (length units), finite and positive.
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. */
export function fef_couple(m: N, a: N, l: N): R {
  return call(() => column(engine().f64.fefCouple(m, a, l)));
}
/** Solve a symmetric positive definite system.
 * @customfunction LDLT_SOLVE
 * @param a Row-major matrix range, at least n² values; lower triangle read; units consistent with Ax=b.
 * @param b Right-hand side range, n values; units consistent with Ax=b.
 * @returns Solution x as a column, units consistent with Ax=b. */
export function ldlt_solve(a: R, b: R): R {
  return call(() => column(engine().f64.ldltSolve(a.flat().length, a.flat(), b.flat())));
}
/** Workspace length for n degrees of freedom.
 * @customfunction WORK_LEN
 * @param n Unitless count, integer from 0 to 65535; result must fit 32 bits.
 * @returns Workspace value count (unitless integer). */
export function work_len(n: N): number {
  return call(() => engine().f64.workLen(integer(n, "n", 65535))[0] ?? 0);
}
/** Check solver buffer lengths.
 * @customfunction CHECK_SLICES
 * @param n Unitless degree-of-freedom count, safe nonnegative integer.
 * @param work Workspace range, at least n(n+1) values; consistent units.
 * @param disp Displacement range, n values (length, radians).
 * @param react Reaction range, n values (force, force times length).
 * @returns TRUE when buffer lengths match (unitless). */
export function check_slices(n: N, work: R, disp: R, react: R): boolean {
  return call(() => {
    const w = work.flat(),
      d = disp.flat(),
      r = react.flat();
    engine().f64.checkSlices(integer(n, "n"), w.length, d.length, w, d, r);
    return true;
  });
}
/** Rotate global distributed load into local axes.
 * @customfunction LOCAL_LOAD
 * @param qx Global X load (force/member length), finite.
 * @param qy Global Y load (force/member length), finite.
 * @param start Start [x, y] (length), finite, read row by row.
 * @param end End [x, y] (length), finite and distinct from start, read row by row.
 * @returns Column [wx, wy] (force/member length). */
export function local_load(qx: N, qy: N, start: R, end: R): R {
  return call(() => column(engine().f64.localLoad(qx, qy, start.flat(), end.flat())));
}
/** Project vertical distributed load into local axes.
 * @customfunction PROJECTED_LOAD
 * @param qy Vertical load (force/horizontal length), finite.
 * @param start Start [x, y] (length), finite, read row by row.
 * @param end End [x, y] (length), finite and distinct from start, read row by row.
 * @returns Column [wx, wy] (force/member length). */
export function projected_load(qy: N, start: R, end: R): R {
  return call(() => column(engine().f64.projectedLoad(qy, start.flat(), end.flat())));
}
/** Local stiffness with end hinges.
 * @customfunction RELEASED_LOCAL_STIFFNESS
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param a Area (length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param l Length (length units), finite and positive.
 * @param release Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both.
 * @returns Entries as a column (force/length, force, force times length), consistent units. */
export function released_local_stiffness(e: N, a: N, i: N, l: N, release: N): R {
  return call(() =>
    column(engine().f64.releasedLocalStiffness(e, a, i, l, integer(release, "release", 3))),
  );
}
/** Local stiffness including shear deformation.
 * @customfunction TIMOSHENKO_LOCAL_STIFFNESS
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param g Shear modulus (force/length²), finite and positive.
 * @param a Area (length²), finite and positive.
 * @param a_shear Shear area (length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param l Length (length units), finite and positive.
 * @returns Entries as a column (force/length, force, force times length), consistent units. */
export function timoshenko_local_stiffness(e: N, g: N, a: N, a_shear: N, i: N, l: N): R {
  return call(() => column(engine().f64.timoshenkoLocalStiffness(e, g, a, a_shear, i, l)));
}
/** Global stiffness including shear deformation.
 * @customfunction TIMOSHENKO_GLOBAL_STIFFNESS
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param g Shear modulus (force/length²), finite and positive.
 * @param a Area (length²), finite and positive.
 * @param a_shear Shear area (length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param start Start [x, y] (length), finite, read row by row.
 * @param end End [x, y] (length), finite and distinct from start, read row by row.
 * @returns Entries as a column (force/length, force, force times length), consistent units. */
export function timoshenko_global_stiffness(
  e: N,
  g: N,
  a: N,
  a_shear: N,
  i: N,
  start: R,
  end: R,
): R {
  return call(() =>
    column(engine().f64.timoshenkoGlobalStiffness(e, g, a, a_shear, i, start.flat(), end.flat())),
  );
}
/** Condense fixed-end forces for hinges.
 * @customfunction RELEASED_FIXED_END
 * @param l Length (length units), finite and positive.
 * @param fef Six finite local entries [N1,V1,M1,N2,V2,M2] (force, force times length).
 * @param release Unitless enum: 0 Neither, 1 Start, 2 End, 3 Both.
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. */
export function released_fixed_end(l: N, fef: R, release: N): R {
  return call(() =>
    column(engine().f64.releasedFixedEnd(l, fef.flat(), integer(release, "release", 3))),
  );
}
/** Local stiffness with rotational springs.
 * @customfunction SPRING_LOCAL_STIFFNESS
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param a Area (length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param l Length (length units), finite and positive.
 * @param k1 Start rotational stiffness (force times length), finite and nonnegative.
 * @param k2 End rotational stiffness (force times length), finite and nonnegative.
 * @returns Entries as a column (force/length, force, force times length), consistent units. */
export function spring_local_stiffness(e: N, a: N, i: N, l: N, k1: N, k2: N): R {
  return call(() => column(engine().f64.springLocalStiffness(e, a, i, l, k1, k2)));
}
/** Condense fixed-end forces for rotational springs.
 * @customfunction SPRING_FIXED_END
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param l Length (length units), finite and positive.
 * @param k1 Start rotational stiffness (force times length), finite and nonnegative.
 * @param k2 End rotational stiffness (force times length), finite and nonnegative.
 * @param fef Six finite local entries [N1,V1,M1,N2,V2,M2] (force, force times length).
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. */
export function spring_fixed_end(e: N, i: N, l: N, k1: N, k2: N, fef: R): R {
  return call(() => column(engine().f64.springFixedEnd(e, i, l, k1, k2, fef.flat())));
}
/** Solve frame displacements and reactions.
 * @customfunction FRAME_SOLVE
 * @param frame Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3.
 * @param work Workspace range, at least n(n+1) values; consistent units.
 * @param disp Displacement range, n values (length, radians).
 * @param react Reaction range, n values (force, force times length).
 * @returns One row: disp (length, radians), then react (force, force times length). */
export function frame_solve(frame: R, work: R, disp: R, react: R): R {
  return call(() => {
    const result = engine().f64.frameSolve(frame.flat());
    check_slices(result.disp.length, work, disp, react);
    return [[...result.disp, ...result.react]];
  });
}
/** Recover local member end forces.
 * @customfunction MEMBER_END_FORCES
 * @param frame Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3.
 * @param disp Displacement range, n values (length, radians).
 * @param out Output range, six values per member (force, force times length).
 * @returns Local forces as a column (force, force times length), [N1,V1,M1,N2,V2,M2]. */
export function member_end_forces(frame: R, disp: R, out: R): R {
  return call(() => {
    const result = engine().f64.memberEndForces(frame.flat(), disp.flat());
    if (out.flat().length !== result.length)
      throw new FrameError(1, "invalid_input", "out", "six values per member required");
    return column(result);
  });
}
/** Solve a frame with prescribed geometric stiffness.
 * @customfunction FRAME_SOLVE_WITH_AXIAL
 * @param frame Frame range: counts [nodes,members,supports,loads,member_loads], then rows [x,y], [start,end,e,area,inertia,release], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz], [member,N1,V1,M1,N2,V2,M2]; finite consistent units, indices in range, flags 0/1, release 0..3.
 * @param axial One finite tension-positive axial force per member (force).
 * @param work Workspace range, at least n(n+1) values; consistent units.
 * @param disp Displacement range, n values (length, radians).
 * @param react Reaction range, n values (force, force times length).
 * @returns One row: disp (length, radians), then react (force, force times length). */
export function frame_solve_with_axial(frame: R, axial: R, work: R, disp: R, react: R): R {
  return call(() => {
    const result = engine().f64.frameSolveWithAxial(frame.flat(), axial.flat());
    check_slices(result.disp.length, work, disp, react);
    return [[...result.disp, ...result.react]];
  });
}

function solved(result: SolveResult, work: R, disp: R, react: R): R {
  check_slices(result.disp.length, work, disp, react);
  return [[...result.disp, ...result.react]];
}
/** Thermal fixed-end forces. @customfunction FEF_THERMAL
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param a Area (length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param alpha Thermal expansion coefficient (inverse temperature), finite.
 * @param dt Uniform temperature change (temperature), finite.
 * @param dt_grad Top minus bottom temperature change (temperature), finite.
 * @param depth Section depth (length), finite and positive. @returns Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). */
export function fef_thermal(e: N, a: N, i: N, alpha: N, dt: N, dt_grad: N, depth: N): R {
  return call(() => column(engine().f64.fefThermal(e, a, i, alpha, dt, dt_grad, depth)));
}
/** Partial linearly varying transverse fixed-end forces. @customfunction FEF_LINEAR
 * @param w1 Load at a (force/length), finite.
 * @param w2 Load at b (force/length), finite.
 * @param a Load start (length), finite and nonnegative, a < b.
 * @param b Load end (length), finite with a < b <= l.
 * @param l Member length (length), finite and positive. @returns Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). */
export function fef_linear(w1: N, w2: N, a: N, b: N, l: N): R {
  return call(() => column(engine().f64.fefLinear(w1, w2, a, b, l)));
}
/** Uniform axial fixed-end forces. @customfunction FEF_AXIAL_UNIFORM
 * @param n Axial distributed load (force/length), finite.
 * @param l Member length (length), finite and positive. @returns Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). */
export function fef_axial_uniform(n: N, l: N): R {
  return call(() => column(engine().f64.fefAxialUniform(n, l)));
}
/** Axial point fixed-end forces. @customfunction FEF_AXIAL_POINT
 * @param p Point force (force), finite.
 * @param a Distance from start (length), finite in [0,l].
 * @param l Member length (length), finite and positive. @returns Local end forces as a column [N1,V1,M1,N2,V2,M2] (force, force times length). */
export function fef_axial_point(p: N, a: N, l: N): R {
  return call(() => column(engine().f64.fefAxialPoint(p, a, l)));
}
/** Local section forces under uniform loads. @customfunction SECTION_FORCES
 * @param q Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).
 * @param w Transverse load (force/length), finite.
 * @param n Axial distributed load (force/length), finite.
 * @param l Member length (length), finite and positive.
 * @param x Station from start (length), finite in [0,l]. @returns One row [N,V,M] (force, force, force times length), N positive in tension. */
export function section_forces(q: R, w: N, n: N, l: N, x: N): R {
  return call(() => [[...engine().f64.sectionForces(q.flat(), w, n, l, x)]]);
}
/** Local section displacements under uniform load. @customfunction SECTION_DEFLECTION
 * @param d Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param w Transverse load (force/length), finite.
 * @param l Member length (length), finite and positive.
 * @param x Station from start (length), finite in [0,l]. @returns One row [u,v] in local axes (length). */
export function section_deflection(d: R, e: N, i: N, w: N, l: N, x: N): R {
  return call(() => [[...engine().f64.sectionDeflection(d.flat(), e, i, w, l, x)]]);
}
/** Local section forces under a transverse point load; left value at a. @customfunction SECTION_FORCES_POINT
 * @param q Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).
 * @param p Point force (force), finite.
 * @param a Distance from start (length), finite in [0,l].
 * @param l Member length (length), finite and positive.
 * @param x Station from start (length), finite in [0,l]. @returns One row [N,V,M] (force, force, force times length), N positive in tension. */
export function section_forces_point(q: R, p: N, a: N, l: N, x: N): R {
  return call(() => [[...engine().f64.sectionForcesPoint(q.flat(), p, a, l, x)]]);
}
/** Local section forces under a partial linear load. @customfunction SECTION_FORCES_LINEAR
 * @param q Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).
 * @param w1 Load at a (force/length), finite.
 * @param w2 Load at b (force/length), finite.
 * @param a Distance from start (length), finite in [0,l].
 * @param b Load end (length), finite with a < b <= l.
 * @param l Member length (length), finite and positive.
 * @param x Station from start (length), finite in [0,l]. @returns One row [N,V,M] (force, force, force times length), N positive in tension. */
export function section_forces_linear(q: R, w1: N, w2: N, a: N, b: N, l: N, x: N): R {
  return call(() => [[...engine().f64.sectionForcesLinear(q.flat(), w1, w2, a, b, l, x)]]);
}
/** Local section forces under a couple; left value at a. @customfunction SECTION_FORCES_COUPLE
 * @param q Six finite local end forces [N1,V1,M1,N2,V2,M2] (force, force times length).
 * @param m Counterclockwise couple (force times length), finite.
 * @param a Distance from start (length), finite in [0,l].
 * @param l Member length (length), finite and positive.
 * @param x Station from start (length), finite in [0,l]. @returns One row [N,V,M] (force, force, force times length), N positive in tension. */
export function section_forces_couple(q: R, m: N, a: N, l: N, x: N): R {
  return call(() => [[...engine().f64.sectionForcesCouple(q.flat(), m, a, l, x)]]);
}
/** Local section displacements under a transverse point load. @customfunction SECTION_DEFLECTION_POINT
 * @param d Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param p Point force (force), finite.
 * @param a Distance from start (length), finite in [0,l].
 * @param l Member length (length), finite and positive.
 * @param x Station from start (length), finite in [0,l]. @returns One row [u,v] in local axes (length). */
export function section_deflection_point(d: R, e: N, i: N, p: N, a: N, l: N, x: N): R {
  return call(() => [[...engine().f64.sectionDeflectionPoint(d.flat(), e, i, p, a, l, x)]]);
}
/** Local section displacements under a couple. @customfunction SECTION_DEFLECTION_COUPLE
 * @param d Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param m Counterclockwise couple (force times length), finite.
 * @param a Distance from start (length), finite in [0,l].
 * @param l Member length (length), finite and positive.
 * @param x Station from start (length), finite in [0,l]. @returns One row [u,v] in local axes (length). */
export function section_deflection_couple(d: R, e: N, i: N, m: N, a: N, l: N, x: N): R {
  return call(() => [[...engine().f64.sectionDeflectionCouple(d.flat(), e, i, m, a, l, x)]]);
}
/** Local section displacements under a partial linear load. @customfunction SECTION_DEFLECTION_LINEAR
 * @param d Six finite local end displacements [u1,v1,theta1,u2,v2,theta2] (length, radians).
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param i Second moment of area (length⁴), finite and positive.
 * @param load Range [w1,w2,a,b]: finite loads (force/length), distances (length), 0 <= a < b <= l.
 * @param l Member length (length), finite and positive.
 * @param x Station from start (length), finite in [0,l]. @returns One row [u,v] in local axes (length). */
export function section_deflection_linear(d: R, e: N, i: N, load: R, l: N, x: N): R {
  return call(() => [[...engine().f64.sectionDeflectionLinear(d.flat(), e, i, load.flat(), l, x)]]);
}
/** Solve frame displacements and reactions. @customfunction FRAME_SOLVE_P_DELTA
 * @param frame Count-led frame range as FRAME_SOLVE; finite consistent units, valid indices and flags.
 * @param max_iter Solve limit (unitless), integer from 1 to 4294967295.
 * @param tol Relative displacement tolerance (unitless), finite and positive.
 * @param axial One finite initial value per member (force); iteration starts from zero.
 * @param work Workspace range, at least n(n+1) values; consistent units.
 * @param disp Displacement range, n values (length, radians for frames).
 * @param react Reaction range, n values (force, force times length for frames). @returns One row: disp (length, radians for frames), react (force, force times length for frames), axial (force), iterations (unitless integer). */
export function frame_solve_p_delta(
  frame: R,
  max_iter: N,
  tol: N,
  axial: R,
  work: R,
  disp: R,
  react: R,
): R {
  return call(() => {
    const values = axial.flat();
    if (values.length !== frame.flat()[1] || values.some((v) => !Number.isFinite(v)))
      throw new FrameError(1, "invalid_input", "axial", "one finite value per member required");
    const limit = integer(max_iter, "max_iter", 0xffffffff);
    const result = engine().f64.frameSolvePDelta(frame.flat(), limit, tol);
    check_slices(result.disp.length, work, disp, react);
    return [[...result.disp, ...result.react, ...result.axial, result.iterations]];
  });
}
/** Solve frame displacements and reactions. @customfunction FRAME_SOLVE_PRESCRIBED
 * @param frame Count-led frame range as FRAME_SOLVE; finite consistent units, valid indices and flags.
 * @param prescribed Finite displacement per dof (length, radians for frames), nonzero only at fixed components.
 * @param work Workspace range, at least n(n+1) values; consistent units.
 * @param disp Displacement range, n values (length, radians for frames).
 * @param react Reaction range, n values (force, force times length for frames). @returns One row: disp (length, radians for frames), react (force, force times length for frames). */
export function frame_solve_prescribed(frame: R, prescribed: R, work: R, disp: R, react: R): R {
  return call(() =>
    solved(engine().f64.frameSolvePrescribed(frame.flat(), prescribed.flat()), work, disp, react),
  );
}
/** Solve truss displacements and reactions. @customfunction TRUSS_SOLVE
 * @param truss Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.
 * @param work Workspace range, at least n(n+1) values; consistent units.
 * @param disp Displacement range, n values (length, radians for frames).
 * @param react Reaction range, n values (force, force times length for frames). @returns One row: disp (length, radians for frames), react (force, force times length for frames). */
export function truss_solve(truss: R, work: R, disp: R, react: R): R {
  return call(() => solved(engine().f64.trussSolve(truss.flat()), work, disp, react));
}
/** Solve truss displacements and reactions. @customfunction TRUSS_SOLVE_IMPOSED
 * @param truss Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.
 * @param strain One finite initial strain per bar (unitless), elongation positive.
 * @param prescribed Finite displacement per dof (length, radians for frames), nonzero only at fixed components.
 * @param work Workspace range, at least n(n+1) values; consistent units.
 * @param disp Displacement range, n values (length, radians for frames).
 * @param react Reaction range, n values (force, force times length for frames). @returns One row: disp (length, radians for frames), react (force, force times length for frames). */
export function truss_solve_imposed(
  truss: R,
  strain: R,
  prescribed: R,
  work: R,
  disp: R,
  react: R,
): R {
  return call(() => {
    const result = engine().f64.trussSolveImposed(
      truss.flat(),
      strain.flat().length,
      strain.flat(),
      prescribed.flat(),
    );
    check_slices(result.disp.length, work, disp, react);
    return [[...result.disp, ...result.react]];
  });
}
/** Recover tension-positive axial bar forces. @customfunction BAR_FORCES
 * @param truss Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.
 * @param disp Displacement range, n values (length, radians for frames).
 * @param out Output range, one force per bar (force). @returns Bar forces as a column (force). */
export function bar_forces(truss: R, disp: R, out: R): R {
  return call(() => {
    const result = engine().f64.barForces(truss.flat(), disp.flat());
    if (out.flat().length !== result.length)
      throw new FrameError(1, "invalid_input", "out", "one value per bar required");
    return column(result);
  });
}
/** Recover tension-positive axial bar forces. @customfunction BAR_FORCES_IMPOSED
 * @param truss Counts [nodes,bars,supports,loads], then rows [x,y], [start,end,e,area], [node,fixX,fixY,fixR,kX,kY,kR], [node,fx,fy,mz] (fixR, kR and mz must be zero); finite coordinates (length), positive e (force/length²), area (length²), nonnegative springs (force/length), finite forces, valid indices, flags 0 or 1.
 * @param strain One finite initial strain per bar (unitless), elongation positive.
 * @param disp Displacement range, n values (length, radians for frames).
 * @param out Output range, one force per bar (force). @returns Bar forces as a column (force). */
export function bar_forces_imposed(truss: R, strain: R, disp: R, out: R): R {
  return call(() => {
    const result = engine().f64.barForcesImposed(
      truss.flat(),
      strain.flat().length,
      strain.flat(),
      disp.flat(),
    );
    if (out.flat().length !== result.length)
      throw new FrameError(1, "invalid_input", "out", "one value per bar required");
    return column(result);
  });
}
function point3(values: R, name: string): number[] {
  const flat = values.flat();
  if (flat.length !== 3) throw new FrameError(1, "invalid_input", name, "three values required");
  return flat;
}
/** Local axes of a space frame member. @customfunction FRAME3D_ROTATION
 * @param start Start coordinates [x, y, z] (length), finite.
 * @param end End coordinates [x, y, z] (length), finite and distinct from start.
 * @param up Direction [x, y, z], finite and not along the member. @returns Rows x, y, z of the rotation matrix as a column. */
export function frame3d_rotation(start: R, end: R, up: R): R {
  return call(() =>
    column(
      engine().f64.frame3dRotation(
        ...point3(start, "start"),
        ...point3(end, "end"),
        ...point3(up, "up"),
      ),
    ),
  );
}
/** Local stiffness of a space frame member. @customfunction FRAME3D_LOCAL_STIFFNESS
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param g Shear modulus (force/length²), finite and positive.
 * @param area Area (length²), finite and positive.
 * @param iy Second moment of area about local y (length⁴), finite and positive.
 * @param iz Second moment of area about local z (length⁴), finite and positive.
 * @param j Torsion constant (length⁴), finite and positive.
 * @param l Member length (length), finite and positive. @returns Row-major 12 by 12 entries as a column, consistent units. */
export function frame3d_local_stiffness(e: N, g: N, area: N, iy: N, iz: N, j: N, l: N): R {
  return call(() => column(engine().f64.frame3dLocalStiffness(e, g, area, iy, iz, j, l)));
}
/** Global stiffness of a space frame member. @customfunction FRAME3D_GLOBAL_STIFFNESS
 * @param e Elastic modulus (force/length²), finite and positive.
 * @param g Shear modulus (force/length²), finite and positive.
 * @param area Area (length²), finite and positive.
 * @param iy Second moment of area about local y (length⁴), finite and positive.
 * @param iz Second moment of area about local z (length⁴), finite and positive.
 * @param j Torsion constant (length⁴), finite and positive.
 * @param start Start coordinates [x, y, z] (length), finite.
 * @param end End coordinates [x, y, z] (length), finite and distinct from start.
 * @param up Direction [x, y, z], finite and not along the member. @returns Row-major 12 by 12 entries as a column, consistent units. */
export function frame3d_global_stiffness(
  e: N,
  g: N,
  area: N,
  iy: N,
  iz: N,
  j: N,
  start: R,
  end: R,
  up: R,
): R {
  return call(() =>
    column(
      engine().f64.frame3dGlobalStiffness(
        e,
        g,
        area,
        iy,
        iz,
        j,
        ...point3(start, "start"),
        ...point3(end, "end"),
        ...point3(up, "up"),
      ),
    ),
  );
}
/** Amplify a first-order sway value for P-Delta. @customfunction FRAME3D_AMPLIFY_P_DELTA_AF
 * @param first_order First-order sway deflection or moment, finite.
 * @param p Compression force (force), 0 <= p < p_cr.
 * @param p_cr Elastic critical load of the sway mode (force), finite. @returns One value in the unit of first_order. */
export function frame3d_amplify_p_delta_af(first_order: N, p: N, p_cr: N): R {
  return call(() => column(engine().f64.frame3dAmplifyPDeltaAf(first_order, p, p_cr)));
}
/** Add load case results, each times its factor. @customfunction FRAME3D_COMBINE
 * @param factors One finite factor per load case.
 * @param cases The values of the first case, then of the second, and so on; equal lengths. @returns The combined values as a column. */
export function frame3d_combine(factors: R, cases: R): R {
  return call(() => {
    const weights = factors.flat();
    const values = cases.flat();
    const length = values.length / weights.length;
    if (!Number.isInteger(length))
      throw new FrameError(1, "invalid_input", "cases", "cases of equal length required");
    return column(engine().f64.frame3dCombine(weights.length, length, weights, values));
  });
}
/** Rotation matrix of an inclined support. @customfunction INCLINED_ROTATION
 * @param cos Cosine of the support angle, finite (unitless).
 * @param sin Sine of the support angle, finite, cos² + sin² = 1 (unitless). @returns Row-major 3 by 3 rotation T as a column (unitless). */
export function inclined_rotation(cos: N, sin: N): R {
  return call(() => column(engine().f64.inclinedRotation(cos, sin)));
}
/** Restrain the local y dof of a node with an inclined support, in a dense system. @customfunction INCLINED_RESTRAIN
 * @param k Row-major n by n stiffness range, n² values; consistent units.
 * @param f Load range, n values; consistent units.
 * @param node Unitless node index from zero, integer, 3 node + 2 < n.
 * @param cos Cosine of the support angle, finite (unitless).
 * @param sin Sine of the support angle, finite (unitless). @returns The rotated k (n² values), then the rotated f (n values), as a column. */
export function inclined_restrain(k: R, f: R, node: N, cos: N, sin: N): R {
  return call(() => {
    const load = f.flat();
    return column(
      engine().f64.inclinedRestrain(load.length, integer(node, "node"), cos, sin, k.flat(), load),
    );
  });
}
/** Rotate the values of a node from local to global axes. @customfunction INCLINED_RESTORE
 * @param v Value range, n values (length, radians or force); consistent units.
 * @param node Unitless node index from zero, integer, 3 node + 2 < n.
 * @param cos Cosine of the support angle, finite (unitless).
 * @param sin Sine of the support angle, finite (unitless). @returns The values in global axes as a column, same units as v. */
export function inclined_restore(v: R, node: N, cos: N, sin: N): R {
  return call(() =>
    column(engine().f64.inclinedRestore(integer(node, "node"), cos, sin, v.flat())),
  );
}
/** Half-bandwidth of a dense matrix. @customfunction HALF_BANDWIDTH
 * @param a Row-major n by n matrix range, n² values; consistent units.
 * @param n Unitless order of the matrix, safe nonnegative integer. @returns The half-bandwidth as one value (unitless integer). */
export function half_bandwidth(a: R, n: N): R {
  return call(() => column(engine().f64.halfBandwidth(integer(n, "n"), a.flat())));
}
/** Copy the lower band of a dense matrix. @customfunction BAND_FROM_DENSE
 * @param a Row-major n by n matrix range, n² values; consistent units.
 * @param n Unitless order of the matrix, safe nonnegative integer.
 * @param bw Unitless half-bandwidth, safe nonnegative integer, not below that of a. @returns Band rows of n (bw + 1) values as a column; row i holds A[i][i-d] at i (bw + 1) + d. */
export function band_from_dense(a: R, n: N, bw: N): R {
  return call(() =>
    column(engine().f64.bandFromDense(integer(n, "n"), integer(bw, "bw"), a.flat())),
  );
}
/** Solve a symmetric positive definite banded system. @customfunction BAND_LDLT_SOLVE
 * @param band Lower band range, n (bw + 1) values, as BAND_FROM_DENSE gives; consistent units.
 * @param bw Unitless half-bandwidth, safe nonnegative integer.
 * @param b Right-hand side range, n values; consistent units. @returns Solution x as a column, units consistent with the band and b. */
export function band_ldlt_solve(band: R, bw: N, b: R): R {
  const rhs = b.flat();
  return call(() =>
    column(engine().f64.bandLdltSolve(integer(bw, "bw"), rhs.length, band.flat(), rhs)),
  );
}
