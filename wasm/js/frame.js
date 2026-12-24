// JavaScript wrapper of the ricemath-frame WebAssembly module.
// It computes nothing: every number comes from the module.

/** Status codes: the kinds of the C library and the call error of the module. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  UNSTABLE: 2,
  NO_VALUE: 3,
  NULL_POINTER: 4,
  PANIC: 5,
  UNKNOWN_ERROR: 6,
  BAD_STD_DEV: 7,
  BAD_CORRELATION: 8,
  UNAVAILABLE: 9,
  BAD_CALL: 100,
});

/** Error of a call: status, code name, detail field name and reason. */
export class FrameError extends Error {
  /**
   * @param {number} status Status of the call (kind plus 256 times argument position).
   * @param {string} code Name of the status kind.
   * @param {string} input Field name of the detail struct.
   * @param {string} reason Reason of the detail struct.
   */
  constructor(status, code, input, reason) {
    super(`${code}: ${input}: ${reason}`);
    this.name = 'FrameError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Result shapes: 'list' is one list; 'solve' is disp and react; 'pdelta' adds axial and iterations.
// Each row: member, function name, argument names, result shape.
/** @typedef {number | Iterable<number>} Input */
/** @typedef {'list' | 'solve' | 'pdelta'} ResultShape */
/** @typedef {Float64Array | import('./frame.js').SolveResult | import('./frame.js').PDeltaResult} Result */
/** @typedef {(name: string, args: Input[]) => Float64Array} Call */
/** @typedef {((...args: Input[]) => Result | UncertainResult) & {argNames: readonly string[]}} Wrapper */
/** @type {Array<[string, string, string[], ResultShape]>} */
const MEMBERS = [
  ['frameLocalStiffness', 'frame_local_stiffness', ['e', 'a', 'i', 'l'], 'list'],
  ['frameGlobalStiffness', 'frame_global_stiffness', ['e', 'a', 'i', 'startX', 'startY', 'endX', 'endY'], 'list'],
  ['trussGlobalStiffness', 'truss_global_stiffness', ['e', 'a', 'startX', 'startY', 'endX', 'endY'], 'list'],
  ['releasedLocalStiffness', 'released_local_stiffness', ['e', 'a', 'i', 'l', 'release'], 'list'],
  ['releasedFixedEnd', 'released_fixed_end', ['l', 'fef', 'release'], 'list'],
  ['localLoad', 'local_load', ['qx', 'qy', 'startX', 'startY', 'endX', 'endY'], 'list'],
  ['projectedLoad', 'projected_load', ['qy', 'startX', 'startY', 'endX', 'endY'], 'list'],
  ['fefUniform', 'fef_uniform', ['w', 'l'], 'list'],
  ['fefPartialUniform', 'fef_partial_uniform', ['w', 'a', 'b', 'l'], 'list'],
  ['fefPoint', 'fef_point', ['p', 'a', 'l'], 'list'],
  ['fefCouple', 'fef_couple', ['m', 'a', 'l'], 'list'],
  ['fefLinear', 'fef_linear', ['w1', 'w2', 'a', 'b', 'l'], 'list'],
  ['fefAxialUniform', 'fef_axial_uniform', ['n', 'l'], 'list'],
  ['fefAxialPoint', 'fef_axial_point', ['p', 'a', 'l'], 'list'],
  ['fefThermal', 'fef_thermal', ['e', 'a', 'i', 'alpha', 'dt', 'dtGrad', 'depth'], 'list'],
  ['sectionForces', 'section_forces', ['q', 'w', 'n', 'l', 'x'], 'list'],
  ['sectionDeflection', 'section_deflection', ['d', 'e', 'i', 'w', 'l', 'x'], 'list'],
  ['ldltSolve', 'ldlt_solve', ['length', 'a', 'b'], 'list'],
  ['workLen', 'work_len', ['n'], 'list'],
  ['trussSolve', 'truss_solve', ['truss'], 'solve'],
  ['barForces', 'bar_forces', ['truss', 'disp'], 'list'],
  ['frameSolve', 'frame_solve', ['frame'], 'solve'],
  ['memberEndForces', 'member_end_forces', ['frame', 'disp'], 'list'],
  ['sectionForcesPoint', 'section_forces_point', ['q', 'p', 'a', 'l', 'x'], 'list'],
  ['sectionForcesLinear', 'section_forces_linear', ['q', 'w1', 'w2', 'a', 'b', 'l', 'x'], 'list'],
  ['sectionForcesCouple', 'section_forces_couple', ['q', 'm', 'a', 'l', 'x'], 'list'],
  ['sectionDeflectionPoint', 'section_deflection_point', ['d', 'e', 'i', 'p', 'a', 'l', 'x'], 'list'],
  ['sectionDeflectionCouple', 'section_deflection_couple', ['d', 'e', 'i', 'm', 'a', 'l', 'x'], 'list'],
  ['sectionDeflectionLinear', 'section_deflection_linear', ['d', 'e', 'i', 'w1', 'w2', 'a', 'b', 'l', 'x'], 'list'],
  ['frameLocalGeometricStiffness', 'frame_local_geometric_stiffness', ['n', 'l'], 'list'],
  ['frameGlobalGeometricStiffness', 'frame_global_geometric_stiffness', ['n', 'startX', 'startY', 'endX', 'endY'], 'list'],
  ['frameSolveWithAxial', 'frame_solve_with_axial', ['frame', 'axial'], 'solve'],
  ['frameSolvePDelta', 'frame_solve_p_delta', ['frame', 'maxIter', 'tol'], 'pdelta'],
  ['frameSolvePrescribed', 'frame_solve_prescribed', ['frame', 'prescribed'], 'solve'],
  ['checkSlices', 'check_slices', ['n', 'workLength', 'dispLength', 'work', 'disp', 'react'], 'list'],
  ['timoshenkoLocalStiffness', 'timoshenko_local_stiffness', ['e', 'g', 'a', 'aShear', 'i', 'l'], 'list'],
  ['timoshenkoGlobalStiffness', 'timoshenko_global_stiffness', ['e', 'g', 'a', 'aShear', 'i', 'startX', 'startY', 'endX', 'endY'], 'list'],
  ['springLocalStiffness', 'spring_local_stiffness', ['e', 'a', 'i', 'l', 'k1', 'k2'], 'list'],
  ['springFixedEnd', 'spring_fixed_end', ['e', 'i', 'l', 'k1', 'k2', 'fef'], 'list'],
  ['trussSolveImposed', 'truss_solve_imposed', ['truss', 'strainLength', 'strain', 'prescribed'], 'solve'],
  ['barForcesImposed', 'bar_forces_imposed', ['truss', 'strainLength', 'strain', 'disp'], 'list'],
  ['frame3dRotation', 'frame3d_rotation', ['startX', 'startY', 'startZ', 'endX', 'endY', 'endZ', 'upX', 'upY', 'upZ'], 'list'],
  ['frame3dLocalStiffness', 'frame3d_local_stiffness', ['e', 'g', 'area', 'iy', 'iz', 'j', 'l'], 'list'],
  ['frame3dGlobalStiffness', 'frame3d_global_stiffness', ['e', 'g', 'area', 'iy', 'iz', 'j', 'startX', 'startY', 'startZ', 'endX', 'endY', 'endZ', 'upX', 'upY', 'upZ'], 'list'],
  ['frame3dAmplifyPDeltaAf', 'frame3d_amplify_p_delta_af', ['firstOrder', 'p', 'pCr'], 'list'],
  ['frame3dCombine', 'frame3d_combine', ['count', 'len', 'factors', 'cases'], 'list'],
  ['inclinedRotation', 'inclined_rotation', ['cos', 'sin'], 'list'],
  ['inclinedRestrain', 'inclined_restrain', ['n', 'node', 'cos', 'sin', 'k', 'f'], 'list'],
  ['inclinedRestore', 'inclined_restore', ['node', 'cos', 'sin', 'v'], 'list'],
  ['halfBandwidth', 'half_bandwidth', ['n', 'a'], 'list'],
  ['bandFromDense', 'band_from_dense', ['n', 'bw', 'a'], 'list'],
  ['bandLdltSolve', 'band_ldlt_solve', ['bw', 'n', 'band', 'b'], 'list'],
];

/**
 * True for a simple record: an object that is not iterable (a plain argument is a number or a list).
 * Called only for an argument that is not a number.
 * @param {unknown} v
 */
function isRecord(v) {
  return typeof v === 'object' && v !== null && !(Symbol.iterator in v);
}

/** @param {Input[]} args */
function hasRecord(args) {
  for (const v of args) {
    if (typeof v !== 'number' && isRecord(v)) return true;
  }
  return false;
}

/**
 * One measured input: a number (exact) or a record { value, stdDev }.
 * @param {unknown} v
 * @param {string} name
 * @returns {[number, number]}
 */
function measured(v, name) {
  if (typeof v === 'number') return [v, 0];
  const rec = /** @type {{value?: unknown, stdDev?: unknown, constructor?: {name?: string}}} */ (v);
  if (rec?.constructor?.name === 'Uncertain') {
    throw new FrameError(
      STATUS.BAD_CALL,
      'bad_call',
      name,
      'an Uncertain object would lose its correlations: pass { value, stdDev } and use the gradient',
    );
  }
  if (typeof rec?.value !== 'number' || typeof rec?.stdDev !== 'number') {
    throw new FrameError(STATUS.BAD_CALL, 'bad_call', name, 'a record needs the number fields value and stdDev');
  }
  return [rec.value, rec.stdDev];
}

/**
 * @typedef {{
 *   value: Float64Array, stdDev: Float64Array, gradient: Float64Array, inputs: number,
 *   warnings: string[], unavailable: Record<string, string>
 * }} UncertainResult
 */

/** The record of a count-led model starts with the node count; a node has 2 (truss) or 3 (frame) dofs. */
/** @type {Record<string, number>} */
const DOFS = { truss_solve: 2, truss_solve_imposed: 2 };

/** @param {Input[]} args */
function flatten(args) {
  const out = [];
  for (const v of args) {
    if (typeof v === 'number') out.push(v);
    else out.push(...v);
  }
  return out;
}

/**
 * @param {ResultShape} kind
 * @param {string} name
 * @param {Float64Array} list
 * @param {Input[]} args
 */
function shape(kind, name, list, args) {
  if (kind === 'list') return list;
  const dofs = (DOFS[name] ?? 3) * flatten(args)[0];
  const disp = list.slice(0, dofs);
  const react = list.slice(dofs, 2 * dofs);
  if (kind === 'solve') return Object.freeze({ disp, react });
  const axial = list.slice(2 * dofs, list.length - 1);
  return Object.freeze({ disp, react, axial, iterations: list[list.length - 1] });
}

/**
 * Exports of the module's numeric call and error-detail ABI.
 * @typedef {WebAssembly.Exports & {
 *   memory: WebAssembly.Memory,
 *   rm_frame_wasm_function_count: () => number,
 *   rm_frame_wasm_function_name: (index: number) => number,
 *   rm_frame_wasm_error_ptr: () => number,
 *   rm_frame_wasm_status_name: (status: number) => number,
 *   rm_frame_wasm_args: (length: number) => number,
 *   rm_frame_wasm_call: (index: number) => number,
 *   rm_frame_wasm_call_f32: (index: number) => number,
 *   rm_frame_wasm_call_u: (index: number) => number,
 *   rm_frame_wasm_u_info: (index: number) => number,
 *   rm_frame_wasm_result_len: () => number,
 *   rm_frame_wasm_result_ptr: () => number,
 *   rm_frame_wasm_version: () => number
 * }} FrameExports
 */

/** File name of the module in the npm package, next to this file. */
const WASM_FILE = 'ricemath_frame_wasm.wasm';

/**
 * Reads the bytes of the packaged module: node:fs for a file URL (Node), fetch otherwise (browser).
 * @returns {Promise<ArrayBuffer | Uint8Array>}
 */
async function packaged() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol !== 'file:') {
    const response = await fetch(url);
    if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
    return response.arrayBuffer();
  }
  // Variable specifiers keep the browser build and the type check free of Node modules.
  const fsName = 'node:fs/promises';
  const urlName = 'node:url';
  /** @type {{readFile: (path: string) => Promise<Uint8Array>}} */
  const fs = await import(fsName);
  /** @type {{fileURLToPath: (url: URL) => string}} */
  const nodeUrl = await import(urlName);
  return fs.readFile(nodeUrl.fileURLToPath(url));
}

/**
 * Loads the module. With no source, it loads the ricemath_frame_wasm.wasm file next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  const bytes = source === undefined ? await packaged() : source;
  const module = bytes instanceof WebAssembly.Module ? bytes : await WebAssembly.compile(/** @type {BufferSource} */ (bytes));
  const { exports } = /** @type {{exports: FrameExports}} */ (await WebAssembly.instantiate(module, {}));
  /** @param {number} ptr */
  const text = (ptr) => {
    const bytes = new Uint8Array(exports.memory.buffer, ptr);
    return new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
  };
  const functionNames = Object.freeze(
    Array.from({ length: exports.rm_frame_wasm_function_count() }, (_, k) => text(exports.rm_frame_wasm_function_name(k))),
  );
  /** @param {number} status */
  const detail = (status) => {
    const view = new DataView(exports.memory.buffer, exports.rm_frame_wasm_error_ptr(), 208);
    /** @param {number} at @param {number} len */
    const cstr = (at, len) => {
      const raw = new Uint8Array(exports.memory.buffer, view.byteOffset + at, len);
      return new TextDecoder().decode(raw.subarray(0, raw.indexOf(0) < 0 ? len : raw.indexOf(0)));
    };
    return new FrameError(status, text(exports.rm_frame_wasm_status_name(status)), cstr(48, 32), cstr(80, 128));
  };
  /** @param {'rm_frame_wasm_call' | 'rm_frame_wasm_call_f32'} entry */
  const precision = (entry) => {
    /** @type {Call} */
    const call = (name, args) => {
      const number = functionNames.indexOf(name);
      if (number < 0) {
        throw new FrameError(STATUS.BAD_CALL, 'bad_call', 'name', `unknown function ${name}`);
      }
      const values = flatten(args);
      const ptr = exports.rm_frame_wasm_args(values.length);
      if (ptr === 0 && values.length > 0) {
        throw new FrameError(STATUS.BAD_CALL, 'bad_call', 'args', 'list too long');
      }
      new Float64Array(exports.memory.buffer, ptr, values.length).set(values);
      const status = exports[entry](number);
      if (status !== 0) throw detail(status);
      const len = exports.rm_frame_wasm_result_len();
      return new Float64Array(exports.memory.buffer, exports.rm_frame_wasm_result_ptr(), len).slice();
    };
    /**
     * The uncertain call: the same arguments, a record { value, stdDev } for a measured input.
     * @param {string} name
     * @param {string[]} argNames
     * @param {Input[]} args
     * @returns {UncertainResult}
     */
    const callU = (name, argNames, args) => {
      const number = functionNames.indexOf(name);
      const info = entry === 'rm_frame_wasm_call' ? exports.rm_frame_wasm_u_info(number) : 0;
      if (info === 0) {
        throw new FrameError(STATUS.BAD_CALL, 'bad_call', name, 'no uncertain form for this function or precision');
      }
      const n = info & 255;
      const m = (info >> 8) & 0xffff;
      const rel = (info >>> 24) & 1;
      if (args.length !== n + rel) {
        throw new FrameError(STATUS.BAD_CALL, 'bad_call', 'args', `expected ${n + rel} arguments`);
      }
      const pairs = args.slice(0, n).map((v, k) => measured(v, argNames[k]));
      const list = [...pairs.map((q) => q[0]), ...args.slice(n), ...pairs.map((q) => q[1])];
      const ptr = exports.rm_frame_wasm_args(list.length);
      new Float64Array(exports.memory.buffer, ptr, list.length).set(/** @type {number[]} */ (list));
      const status = exports.rm_frame_wasm_call_u(number);
      if (status !== 0) throw detail(status);
      const out = new Float64Array(exports.memory.buffer, exports.rm_frame_wasm_result_ptr(), exports.rm_frame_wasm_result_len()).slice();
      /** @type {string[]} */
      const warnings = [];
      /** @type {Record<string, string>} */
      const unavailable = {};
      for (let k = 0; k < m; k += 1) {
        const note = out[2 * m + k];
        const kind = note & 255;
        const at = argNames[(note >> 8) - 1];
        if (kind === 1) {
          const text = `near_limit: input ${at}: the nominal value plus or minus 2 std_dev leaves its range`;
          if (!warnings.includes(text)) warnings.push(text);
        } else if (kind === 2) {
          unavailable[String(k)] = 'no correct std_dev exists for this output';
        }
      }
      for (const w of warnings) console.warn(w);
      return Object.freeze({
        value: out.slice(0, m),
        stdDev: out.slice(m, 2 * m),
        gradient: out.slice(3 * m),
        inputs: n,
        warnings,
        unavailable,
      });
    };
    /** @type {{call: Call} & Record<string, Wrapper | Call>} */
    const api = { call };
    for (const [member, name, argNames, kind] of MEMBERS) {
      /** @param {...Input} args */
      const fn = (...args) => (hasRecord(args) ? callU(name, argNames, args) : shape(kind, name, call(name, args), args));
      fn.argNames = Object.freeze([...argNames]);
      api[member] = fn;
    }
    return Object.freeze(api);
  };
  return Object.freeze({
    version: text(exports.rm_frame_wasm_version()),
    exports,
    functionNames,
    f64: precision('rm_frame_wasm_call'),
    f32: precision('rm_frame_wasm_call_f32'),
  });
}
