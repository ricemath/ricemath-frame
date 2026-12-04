function [out, err] = frame_solve_with_axial(model, axial)
  % FRAME_SOLVE_WITH_AXIAL  Call rm_frame_frame_solve_with_axial; indices start at zero.
  % Inputs: real vectors; any single input selects the _f32 export.
  % Model: counts [nodes elements supports loads (member_loads for frames)],
  % then records in C field order: nodes 2, bars 4/members 6, supports 7,
  % loads 4, member_loads 7 values. All records are flattened in row order.
  % Output: column [disp; react] for solves; P-delta adds axial; iterations.
  % Other outputs: solution b, forces, checked n, work length, or zero for checks.
  % Errors: ricemath:frame:<C error kind>, with detail field and reason.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('frame_solve_with_axial', model, axial);
  else
    [out, err] = ricemath_frame_call('frame_solve_with_axial', model, axial);
  end
end
