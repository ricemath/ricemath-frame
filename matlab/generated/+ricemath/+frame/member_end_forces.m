function [out, err] = member_end_forces(model, disp)
  % MEMBER_END_FORCES  Call rm_frame_member_end_forces; indices start at zero.
  % Inputs: real vectors; any single input selects the _f32 export.
  % Model: counts [nodes elements supports loads (member_loads for frames)],
  % then records in C field order: nodes 2, bars 4/members 6, supports 7,
  % loads 4, member_loads 7 values. All records are flattened in row order.
  % Output: column [disp; react] for solves; P-delta adds axial; iterations.
  % Other outputs: solution b, forces, checked n, work length, or zero for checks.
  % Errors: ricemath:frame:<C error kind>, with detail field and reason.
  % Copyright (c) 2026 Kevin J. Rice
  if nargout < 2
    out = ricemath_frame_call('member_end_forces', model, disp);
  else
    [out, err] = ricemath_frame_call('member_end_forces', model, disp);
  end
end
