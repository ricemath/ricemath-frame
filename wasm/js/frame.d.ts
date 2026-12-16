export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  UNSTABLE: 2;
  NO_VALUE: 3;
  NULL_POINTER: 4;
  PANIC: 5;
  UNKNOWN_ERROR: 6;
  BAD_CALL: 100;
}>;

export class FrameError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}

/** A number, or a list that is spread into the argument list. */
export type Arg = number | ArrayLike<number>;
/** Displacements and reactions of a solve. */
export type SolveResult = Readonly<{ disp: Float64Array; react: Float64Array }>;
/** Result of the P-delta solve. */
export type PDeltaResult = Readonly<{
  disp: Float64Array;
  react: Float64Array;
  axial: Float64Array;
  iterations: number;
}>;
type List = (...args: Arg[]) => Float64Array;
type Solve = (...args: Arg[]) => SolveResult;

export interface Functions {
  call(name: string, args: Arg[]): Float64Array;
  frameLocalStiffness: List;
  frameGlobalStiffness: List;
  trussGlobalStiffness: List;
  releasedLocalStiffness: List;
  releasedFixedEnd: List;
  localLoad: List;
  projectedLoad: List;
  fefUniform: List;
  fefPartialUniform: List;
  fefPoint: List;
  fefCouple: List;
  fefLinear: List;
  fefAxialUniform: List;
  fefAxialPoint: List;
  fefThermal: List;
  sectionForces: List;
  sectionDeflection: List;
  ldltSolve: List;
  workLen: List;
  trussSolve: Solve;
  barForces: List;
  frameSolve: Solve;
  memberEndForces: List;
  sectionForcesPoint: List;
  sectionForcesLinear: List;
  sectionForcesCouple: List;
  sectionDeflectionPoint: List;
  sectionDeflectionCouple: List;
  sectionDeflectionLinear: List;
  frameLocalGeometricStiffness: List;
  frameGlobalGeometricStiffness: List;
  frameSolveWithAxial: Solve;
  frameSolvePDelta: (...args: Arg[]) => PDeltaResult;
  frameSolvePrescribed: Solve;
  checkSlices: List;
  timoshenkoLocalStiffness: List;
  timoshenkoGlobalStiffness: List;
  springLocalStiffness: List;
  springFixedEnd: List;
  trussSolveImposed: Solve;
  barForcesImposed: List;
  frame3dRotation: List;
  frame3dLocalStiffness: List;
  frame3dGlobalStiffness: List;
  frame3dAmplifyPDeltaAf: List;
  frame3dCombine: List;
  inclinedRotation: List;
  /** Gives the rotated `k` (n * n values) followed by the rotated `f` (n values). */
  inclinedRestrain: List;
  inclinedRestore: List;
  halfBandwidth: List;
  bandFromDense: List;
  bandLdltSolve: List;
}

export interface Module {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}

/** Loads the module from `source`; with no source, from the ricemath_frame_wasm.wasm file next to frame.js. */
export function load(source?:ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
