import { FrameError, STATUS } from "../../wasm/js/frame.js";
import type { Module } from "../../wasm/js/frame.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let current: Module | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Module): void {
  current = value;
}

export function engine(): Module {
  if (!current) throw new Error("Excel engine has not been initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof FrameError)) throw error;
    const kind = error.status % 256;
    const bad: number[] = [
      STATUS.INVALID_INPUT,
      STATUS.NO_VALUE,
      STATUS.BAD_STD_DEV,
      STATUS.BAD_CORRELATION,
    ];
    const code = bad.includes(kind) ? "#NUM!" : kind === STATUS.UNAVAILABLE ? "#N/A" : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.reason}`);
  }
}
