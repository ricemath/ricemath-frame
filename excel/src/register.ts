import { load } from "../../wasm/js/frame.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const associations = {
  FRAME_LOCAL_STIFFNESS: functions.frame_local_stiffness,
  FRAME_GLOBAL_STIFFNESS: functions.frame_global_stiffness,
  TRUSS_GLOBAL_STIFFNESS: functions.truss_global_stiffness,
  FRAME_LOCAL_GEOMETRIC_STIFFNESS: functions.frame_local_geometric_stiffness,
  FRAME_GLOBAL_GEOMETRIC_STIFFNESS: functions.frame_global_geometric_stiffness,
  FEF_UNIFORM: functions.fef_uniform,
  FEF_PARTIAL_UNIFORM: functions.fef_partial_uniform,
  FEF_POINT: functions.fef_point,
  FEF_COUPLE: functions.fef_couple,
  LDLT_SOLVE: functions.ldlt_solve,
  WORK_LEN: functions.work_len,
  CHECK_SLICES: functions.check_slices,
  LOCAL_LOAD: functions.local_load,
  PROJECTED_LOAD: functions.projected_load,
  RELEASED_LOCAL_STIFFNESS: functions.released_local_stiffness,
  TIMOSHENKO_LOCAL_STIFFNESS: functions.timoshenko_local_stiffness,
  TIMOSHENKO_GLOBAL_STIFFNESS: functions.timoshenko_global_stiffness,
  RELEASED_FIXED_END: functions.released_fixed_end,
  SPRING_LOCAL_STIFFNESS: functions.spring_local_stiffness,
  SPRING_FIXED_END: functions.spring_fixed_end,
  FRAME_SOLVE: functions.frame_solve,
  MEMBER_END_FORCES: functions.member_end_forces,
  FRAME_SOLVE_WITH_AXIAL: functions.frame_solve_with_axial,
  FEF_THERMAL: functions.fef_thermal,
  FEF_LINEAR: functions.fef_linear,
  FEF_AXIAL_UNIFORM: functions.fef_axial_uniform,
  FEF_AXIAL_POINT: functions.fef_axial_point,
  SECTION_FORCES: functions.section_forces,
  SECTION_DEFLECTION: functions.section_deflection,
  SECTION_FORCES_POINT: functions.section_forces_point,
  SECTION_FORCES_LINEAR: functions.section_forces_linear,
  SECTION_FORCES_COUPLE: functions.section_forces_couple,
  SECTION_DEFLECTION_POINT: functions.section_deflection_point,
  SECTION_DEFLECTION_COUPLE: functions.section_deflection_couple,
  SECTION_DEFLECTION_LINEAR: functions.section_deflection_linear,
  FRAME_SOLVE_P_DELTA: functions.frame_solve_p_delta,
  FRAME_SOLVE_PRESCRIBED: functions.frame_solve_prescribed,
  TRUSS_SOLVE: functions.truss_solve,
  TRUSS_SOLVE_IMPOSED: functions.truss_solve_imposed,
  BAR_FORCES: functions.bar_forces,
  BAR_FORCES_IMPOSED: functions.bar_forces_imposed,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_frame_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(associations)) CustomFunctions.associate(id, fn);
});
