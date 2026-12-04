import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/frame.js";
import { setEngine } from "../src/engine.ts";
import {
  fef_uniform,
  local_load,
  fef_thermal,
  section_forces,
  ldlt_solve,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, calculate: () => number[][]): void {
  let result: string;
  try {
    result = calculate()
      .map((row: number[]): string =>
        row.map((value: number): string => value.toPrecision(12)).join(", "),
      )
      .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    result = error.message.startsWith("#VALUE!") ? "#VALUE!" : error.message;
  }
  process.stdout.write(`${formula} | ${result}\n`);
}

process.stdout.write("Formula | Result (rows separated by ;, columns by ,)\n");
cell("=FRAME.FEF_UNIFORM(10,4)", (): number[][] => fef_uniform(10, 4));
cell("=FRAME.LOCAL_LOAD(0,-10,{0,0},{3,4})", (): number[][] =>
  local_load(0, -10, [[0, 0]], [[3, 4]]),
);
cell("=FRAME.FEF_THERMAL(200,3,4,0.01,2,0,2)", (): number[][] =>
  fef_thermal(200, 3, 4, 0.01, 2, 0, 2),
);
cell("=FRAME.SECTION_FORCES({0,-20,-13,0,-20,13},10,0,4,2)", (): number[][] =>
  section_forces([[0, -20, -13, 0, -20, 13]], 10, 0, 4, 2),
);
cell("=FRAME.LDLT_SOLVE({4,1;1,3},{1;2})", (): number[][] =>
  ldlt_solve(
    [
      [4, 1],
      [1, 3],
    ],
    [[1], [2]],
  ),
);
cell("=FRAME.FEF_UNIFORM(10,-4)", (): number[][] => fef_uniform(10, -4));
cell("=FRAME.LDLT_SOLVE({0},{1})", (): number[][] => ldlt_solve([[0]], [[1]]));
