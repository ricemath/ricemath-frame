export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  UNSTABLE: 2;
  NO_VALUE: 3;
  NULL_POINTER: 4;
  PANIC: 5;
  UNKNOWN_ERROR: 6;
  BAD_STD_DEV: 7;
  BAD_CORRELATION: 8;
  UNAVAILABLE: 9;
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
/** A measured number: the value and its standard deviation (in the unit of the value). */
export type Measured = Readonly<{ value: number; stdDev: number }>;
/** An argument of the uncertain call: a plain number or a measured number. */
export type UArg = number | Measured;
/** Result of the uncertain call; the gradient has one row of inputs for each output, row by row. */
export type UncertainResult = Readonly<{
  value: Float64Array;
  stdDev: Float64Array;
  gradient: Float64Array;
  inputs: number;
  /** One text for each input that is near the end of its range (near_limit). */
  warnings: string[];
  /** Output number to the reason, for an output that has no correct standard deviation. */
  unavailable: Record<string, string>;
}>;
/** The plain call comes first; a call with a measured number gives an uncertain result. */
type UList = {
  (...args: Arg[]): Float64Array;
  (...args: (Arg | Measured)[]): UncertainResult;
};
type Solve = (...args: Arg[]) => SolveResult;

export interface Functions {
  call(name: string, args: Arg[]): Float64Array;
  frameLocalStiffness: UList;
  frameGlobalStiffness: UList;
  trussGlobalStiffness: UList;
  releasedLocalStiffness: UList;
  releasedFixedEnd: UList;
  localLoad: UList;
  projectedLoad: UList;
  fefUniform: UList;
  fefPartialUniform: UList;
  fefPoint: UList;
  fefCouple: UList;
  fefLinear: UList;
  fefAxialUniform: UList;
  fefAxialPoint: UList;
  fefThermal: UList;
  sectionForces: UList;
  sectionDeflection: UList;
  ldltSolve: List;
  workLen: List;
  trussSolve: Solve;
  barForces: List;
  frameSolve: Solve;
  memberEndForces: List;
  sectionForcesPoint: UList;
  sectionForcesLinear: UList;
  sectionForcesCouple: UList;
  sectionDeflectionPoint: UList;
  sectionDeflectionCouple: UList;
  sectionDeflectionLinear: UList;
  frameLocalGeometricStiffness: UList;
  frameGlobalGeometricStiffness: UList;
  frameSolveWithAxial: Solve;
  frameSolvePDelta: (...args: Arg[]) => PDeltaResult;
  frameSolvePrescribed: Solve;
  checkSlices: List;
  timoshenkoLocalStiffness: UList;
  timoshenkoGlobalStiffness: UList;
  springLocalStiffness: UList;
  springFixedEnd: UList;
  trussSolveImposed: Solve;
  barForcesImposed: List;
  frame3dRotation: List;
  frame3dLocalStiffness: UList;
  frame3dGlobalStiffness: UList;
  frame3dAmplifyPDeltaAf: UList;
  frame3dCombine: List;
  inclinedRotation: UList;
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
