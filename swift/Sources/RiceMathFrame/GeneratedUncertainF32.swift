// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
// Each call wraps one function of the C library.

import CRiceMathFrame

/// Calls `rm_frame_frame_local_stiffness_f32_u`.
public func frameLocalStiffnessUncertain(e: Uncertain<Float>, a: Uncertain<Float>, i: Uncertain<Float>, l: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_local_stiffness_f32_u(rawE, rawA, rawI, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_frame_local_geometric_stiffness_f32_u`.
public func frameLocalGeometricStiffnessUncertain(n: Uncertain<Float>, l: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawN = rm_measured_f32(value: n.value, std_dev: n.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_local_geometric_stiffness_f32_u(rawN, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_released_local_stiffness_f32_u`.
public func releasedLocalStiffnessUncertain(e: Uncertain<Float>, a: Uncertain<Float>, i: Uncertain<Float>, l: Uncertain<Float>, release: Int32) throws -> [Measured<Float>] {
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_released_local_stiffness_f32_u(rawE, rawA, rawI, rawL, release, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_timoshenko_local_stiffness_f32_u`.
public func timoshenkoLocalStiffnessUncertain(e: Uncertain<Float>, g: Uncertain<Float>, a: Uncertain<Float>, aShear: Uncertain<Float>, i: Uncertain<Float>, l: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawG = rm_measured_f32(value: g.value, std_dev: g.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawAshear = rm_measured_f32(value: aShear.value, std_dev: aShear.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_timoshenko_local_stiffness_f32_u(rawE, rawG, rawA, rawAshear, rawI, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_spring_local_stiffness_f32_u`.
public func springLocalStiffnessUncertain(e: Uncertain<Float>, a: Uncertain<Float>, i: Uncertain<Float>, l: Uncertain<Float>, k1: Uncertain<Float>, k2: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    let rawK1 = rm_measured_f32(value: k1.value, std_dev: k1.stdDev)
    let rawK2 = rm_measured_f32(value: k2.value, std_dev: k2.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_spring_local_stiffness_f32_u(rawE, rawA, rawI, rawL, rawK1, rawK2, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_inclined_rotation_f32_u`.
public func inclinedRotationUncertain(cos: Uncertain<Float>, sin: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawCos = rm_measured_f32(value: cos.value, std_dev: cos.stdDev)
    let rawSin = rm_measured_f32(value: sin.value, std_dev: sin.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 9)
    var detail = rm_frame_error_detail()
    let code = rm_frame_inclined_rotation_f32_u(rawCos, rawSin, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_uniform_f32_u`.
public func fefUniformUncertain(w: Uncertain<Float>, l: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawW = rm_measured_f32(value: w.value, std_dev: w.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_uniform_f32_u(rawW, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_partial_uniform_f32_u`.
public func fefPartialUniformUncertain(w: Uncertain<Float>, a: Uncertain<Float>, b: Uncertain<Float>, l: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawW = rm_measured_f32(value: w.value, std_dev: w.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawB = rm_measured_f32(value: b.value, std_dev: b.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_partial_uniform_f32_u(rawW, rawA, rawB, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_point_f32_u`.
public func fefPointUncertain(p: Uncertain<Float>, a: Uncertain<Float>, l: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawP = rm_measured_f32(value: p.value, std_dev: p.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_point_f32_u(rawP, rawA, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_couple_f32_u`.
public func fefCoupleUncertain(m: Uncertain<Float>, a: Uncertain<Float>, l: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawM = rm_measured_f32(value: m.value, std_dev: m.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_couple_f32_u(rawM, rawA, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_linear_f32_u`.
public func fefLinearUncertain(w1: Uncertain<Float>, w2: Uncertain<Float>, a: Uncertain<Float>, b: Uncertain<Float>, l: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawW1 = rm_measured_f32(value: w1.value, std_dev: w1.stdDev)
    let rawW2 = rm_measured_f32(value: w2.value, std_dev: w2.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawB = rm_measured_f32(value: b.value, std_dev: b.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_linear_f32_u(rawW1, rawW2, rawA, rawB, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_axial_uniform_f32_u`.
public func fefAxialUniformUncertain(n: Uncertain<Float>, l: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawN = rm_measured_f32(value: n.value, std_dev: n.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_axial_uniform_f32_u(rawN, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_axial_point_f32_u`.
public func fefAxialPointUncertain(p: Uncertain<Float>, a: Uncertain<Float>, l: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawP = rm_measured_f32(value: p.value, std_dev: p.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_axial_point_f32_u(rawP, rawA, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_thermal_f32_u`.
public func fefThermalUncertain(e: Uncertain<Float>, a: Uncertain<Float>, i: Uncertain<Float>, alpha: Uncertain<Float>, dt: Uncertain<Float>, dtGrad: Uncertain<Float>, depth: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawAlpha = rm_measured_f32(value: alpha.value, std_dev: alpha.stdDev)
    let rawDt = rm_measured_f32(value: dt.value, std_dev: dt.stdDev)
    let rawDtgrad = rm_measured_f32(value: dtGrad.value, std_dev: dtGrad.stdDev)
    let rawDepth = rm_measured_f32(value: depth.value, std_dev: depth.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_thermal_f32_u(rawE, rawA, rawI, rawAlpha, rawDt, rawDtgrad, rawDepth, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_frame3d_local_stiffness_f32_u`.
public func frame3dLocalStiffnessUncertain(e: Uncertain<Float>, g: Uncertain<Float>, area: Uncertain<Float>, iy: Uncertain<Float>, iz: Uncertain<Float>, j: Uncertain<Float>, l: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawG = rm_measured_f32(value: g.value, std_dev: g.stdDev)
    let rawArea = rm_measured_f32(value: area.value, std_dev: area.stdDev)
    let rawIy = rm_measured_f32(value: iy.value, std_dev: iy.stdDev)
    let rawIz = rm_measured_f32(value: iz.value, std_dev: iz.stdDev)
    let rawJ = rm_measured_f32(value: j.value, std_dev: j.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 144)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_local_stiffness_f32_u(rawE, rawG, rawArea, rawIy, rawIz, rawJ, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_frame3d_amplify_p_delta_af_f32_u`.
public func frame3dAmplifyPDeltaAfUncertain(firstOrder: Uncertain<Float>, p: Uncertain<Float>, pCr: Uncertain<Float>) throws -> Measured<Float> {
    let rawFirstorder = rm_measured_f32(value: firstOrder.value, std_dev: firstOrder.stdDev)
    let rawP = rm_measured_f32(value: p.value, std_dev: p.stdDev)
    let rawPcr = rm_measured_f32(value: pCr.value, std_dev: pCr.stdDev)
    var out = rm_measured_out_f32()
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_amplify_p_delta_af_f32_u(rawFirstorder, rawP, rawPcr, &out, &detail)
    try check(code, &detail)
    return Measured(value: out.value, stdDev: out.std_dev, note: Note(code: out.note))
}

/// Calls `rm_frame_frame_global_stiffness_f32_u`.
public func frameGlobalStiffnessUncertain(e: Uncertain<Float>, a: Uncertain<Float>, i: Uncertain<Float>, s0: Uncertain<Float>, s1: Uncertain<Float>, t0: Uncertain<Float>, t1: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawS0 = rm_measured_f32(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured_f32(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured_f32(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured_f32(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_global_stiffness_f32_u(rawE, rawA, rawI, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_truss_global_stiffness_f32_u`.
public func trussGlobalStiffnessUncertain(e: Uncertain<Float>, a: Uncertain<Float>, s0: Uncertain<Float>, s1: Uncertain<Float>, t0: Uncertain<Float>, t1: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawS0 = rm_measured_f32(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured_f32(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured_f32(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured_f32(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 16)
    var detail = rm_frame_error_detail()
    let code = rm_frame_truss_global_stiffness_f32_u(rawE, rawA, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_frame_global_geometric_stiffness_f32_u`.
public func frameGlobalGeometricStiffnessUncertain(n: Uncertain<Float>, s0: Uncertain<Float>, s1: Uncertain<Float>, t0: Uncertain<Float>, t1: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawN = rm_measured_f32(value: n.value, std_dev: n.stdDev)
    let rawS0 = rm_measured_f32(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured_f32(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured_f32(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured_f32(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_global_geometric_stiffness_f32_u(rawN, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_frame3d_global_stiffness_f32_u`.
public func frame3dGlobalStiffnessUncertain(e: Uncertain<Float>, g: Uncertain<Float>, area: Uncertain<Float>, iy: Uncertain<Float>, iz: Uncertain<Float>, j: Uncertain<Float>, s0: Uncertain<Float>, s1: Uncertain<Float>, s2: Uncertain<Float>, t0: Uncertain<Float>, t1: Uncertain<Float>, t2: Uncertain<Float>, u0: Uncertain<Float>, u1: Uncertain<Float>, u2: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawG = rm_measured_f32(value: g.value, std_dev: g.stdDev)
    let rawArea = rm_measured_f32(value: area.value, std_dev: area.stdDev)
    let rawIy = rm_measured_f32(value: iy.value, std_dev: iy.stdDev)
    let rawIz = rm_measured_f32(value: iz.value, std_dev: iz.stdDev)
    let rawJ = rm_measured_f32(value: j.value, std_dev: j.stdDev)
    let rawS0 = rm_measured_f32(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured_f32(value: s1.value, std_dev: s1.stdDev)
    let rawS2 = rm_measured_f32(value: s2.value, std_dev: s2.stdDev)
    let rawT0 = rm_measured_f32(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured_f32(value: t1.value, std_dev: t1.stdDev)
    let rawT2 = rm_measured_f32(value: t2.value, std_dev: t2.stdDev)
    let rawU0 = rm_measured_f32(value: u0.value, std_dev: u0.stdDev)
    let rawU1 = rm_measured_f32(value: u1.value, std_dev: u1.stdDev)
    let rawU2 = rm_measured_f32(value: u2.value, std_dev: u2.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 144)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_global_stiffness_f32_u(rawE, rawG, rawArea, rawIy, rawIz, rawJ, rawS0, rawS1, rawS2, rawT0, rawT1, rawT2, rawU0, rawU1, rawU2, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_local_load_f32_u`.
public func localLoadUncertain(qx: Uncertain<Float>, qy: Uncertain<Float>, s0: Uncertain<Float>, s1: Uncertain<Float>, t0: Uncertain<Float>, t1: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawQx = rm_measured_f32(value: qx.value, std_dev: qx.stdDev)
    let rawQy = rm_measured_f32(value: qy.value, std_dev: qy.stdDev)
    let rawS0 = rm_measured_f32(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured_f32(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured_f32(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured_f32(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_local_load_f32_u(rawQx, rawQy, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_projected_load_f32_u`.
public func projectedLoadUncertain(qy: Uncertain<Float>, s0: Uncertain<Float>, s1: Uncertain<Float>, t0: Uncertain<Float>, t1: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawQy = rm_measured_f32(value: qy.value, std_dev: qy.stdDev)
    let rawS0 = rm_measured_f32(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured_f32(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured_f32(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured_f32(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_projected_load_f32_u(rawQy, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_timoshenko_global_stiffness_f32_u`.
public func timoshenkoGlobalStiffnessUncertain(e: Uncertain<Float>, g: Uncertain<Float>, a: Uncertain<Float>, aShear: Uncertain<Float>, i: Uncertain<Float>, s0: Uncertain<Float>, s1: Uncertain<Float>, t0: Uncertain<Float>, t1: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawG = rm_measured_f32(value: g.value, std_dev: g.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawAshear = rm_measured_f32(value: aShear.value, std_dev: aShear.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawS0 = rm_measured_f32(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured_f32(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured_f32(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured_f32(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_timoshenko_global_stiffness_f32_u(rawE, rawG, rawA, rawAshear, rawI, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_released_fixed_end_f32_u`.
public func releasedFixedEndUncertain(l: Uncertain<Float>, f0: Uncertain<Float>, f1: Uncertain<Float>, f2: Uncertain<Float>, f3: Uncertain<Float>, f4: Uncertain<Float>, f5: Uncertain<Float>, release: Int32) throws -> [Measured<Float>] {
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    let rawF0 = rm_measured_f32(value: f0.value, std_dev: f0.stdDev)
    let rawF1 = rm_measured_f32(value: f1.value, std_dev: f1.stdDev)
    let rawF2 = rm_measured_f32(value: f2.value, std_dev: f2.stdDev)
    let rawF3 = rm_measured_f32(value: f3.value, std_dev: f3.stdDev)
    let rawF4 = rm_measured_f32(value: f4.value, std_dev: f4.stdDev)
    let rawF5 = rm_measured_f32(value: f5.value, std_dev: f5.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_released_fixed_end_f32_u(rawL, rawF0, rawF1, rawF2, rawF3, rawF4, rawF5, release, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_spring_fixed_end_f32_u`.
public func springFixedEndUncertain(e: Uncertain<Float>, i: Uncertain<Float>, l: Uncertain<Float>, k1: Uncertain<Float>, k2: Uncertain<Float>, f0: Uncertain<Float>, f1: Uncertain<Float>, f2: Uncertain<Float>, f3: Uncertain<Float>, f4: Uncertain<Float>, f5: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    let rawK1 = rm_measured_f32(value: k1.value, std_dev: k1.stdDev)
    let rawK2 = rm_measured_f32(value: k2.value, std_dev: k2.stdDev)
    let rawF0 = rm_measured_f32(value: f0.value, std_dev: f0.stdDev)
    let rawF1 = rm_measured_f32(value: f1.value, std_dev: f1.stdDev)
    let rawF2 = rm_measured_f32(value: f2.value, std_dev: f2.stdDev)
    let rawF3 = rm_measured_f32(value: f3.value, std_dev: f3.stdDev)
    let rawF4 = rm_measured_f32(value: f4.value, std_dev: f4.stdDev)
    let rawF5 = rm_measured_f32(value: f5.value, std_dev: f5.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_spring_fixed_end_f32_u(rawE, rawI, rawL, rawK1, rawK2, rawF0, rawF1, rawF2, rawF3, rawF4, rawF5, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_forces_f32_u`.
public func sectionForcesUncertain(q0: Uncertain<Float>, q1: Uncertain<Float>, q2: Uncertain<Float>, q3: Uncertain<Float>, q4: Uncertain<Float>, q5: Uncertain<Float>, w: Uncertain<Float>, n: Uncertain<Float>, l: Uncertain<Float>, x: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawQ0 = rm_measured_f32(value: q0.value, std_dev: q0.stdDev)
    let rawQ1 = rm_measured_f32(value: q1.value, std_dev: q1.stdDev)
    let rawQ2 = rm_measured_f32(value: q2.value, std_dev: q2.stdDev)
    let rawQ3 = rm_measured_f32(value: q3.value, std_dev: q3.stdDev)
    let rawQ4 = rm_measured_f32(value: q4.value, std_dev: q4.stdDev)
    let rawQ5 = rm_measured_f32(value: q5.value, std_dev: q5.stdDev)
    let rawW = rm_measured_f32(value: w.value, std_dev: w.stdDev)
    let rawN = rm_measured_f32(value: n.value, std_dev: n.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured_f32(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_f32_u(rawQ0, rawQ1, rawQ2, rawQ3, rawQ4, rawQ5, rawW, rawN, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_deflection_f32_u`.
public func sectionDeflectionUncertain(d0: Uncertain<Float>, d1: Uncertain<Float>, d2: Uncertain<Float>, d3: Uncertain<Float>, d4: Uncertain<Float>, d5: Uncertain<Float>, e: Uncertain<Float>, i: Uncertain<Float>, w: Uncertain<Float>, l: Uncertain<Float>, x: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawD0 = rm_measured_f32(value: d0.value, std_dev: d0.stdDev)
    let rawD1 = rm_measured_f32(value: d1.value, std_dev: d1.stdDev)
    let rawD2 = rm_measured_f32(value: d2.value, std_dev: d2.stdDev)
    let rawD3 = rm_measured_f32(value: d3.value, std_dev: d3.stdDev)
    let rawD4 = rm_measured_f32(value: d4.value, std_dev: d4.stdDev)
    let rawD5 = rm_measured_f32(value: d5.value, std_dev: d5.stdDev)
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawW = rm_measured_f32(value: w.value, std_dev: w.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured_f32(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_f32_u(rawD0, rawD1, rawD2, rawD3, rawD4, rawD5, rawE, rawI, rawW, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_forces_point_f32_u`.
public func sectionForcesPointUncertain(q0: Uncertain<Float>, q1: Uncertain<Float>, q2: Uncertain<Float>, q3: Uncertain<Float>, q4: Uncertain<Float>, q5: Uncertain<Float>, p: Uncertain<Float>, a: Uncertain<Float>, l: Uncertain<Float>, x: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawQ0 = rm_measured_f32(value: q0.value, std_dev: q0.stdDev)
    let rawQ1 = rm_measured_f32(value: q1.value, std_dev: q1.stdDev)
    let rawQ2 = rm_measured_f32(value: q2.value, std_dev: q2.stdDev)
    let rawQ3 = rm_measured_f32(value: q3.value, std_dev: q3.stdDev)
    let rawQ4 = rm_measured_f32(value: q4.value, std_dev: q4.stdDev)
    let rawQ5 = rm_measured_f32(value: q5.value, std_dev: q5.stdDev)
    let rawP = rm_measured_f32(value: p.value, std_dev: p.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured_f32(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_point_f32_u(rawQ0, rawQ1, rawQ2, rawQ3, rawQ4, rawQ5, rawP, rawA, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_forces_couple_f32_u`.
public func sectionForcesCoupleUncertain(q0: Uncertain<Float>, q1: Uncertain<Float>, q2: Uncertain<Float>, q3: Uncertain<Float>, q4: Uncertain<Float>, q5: Uncertain<Float>, m: Uncertain<Float>, a: Uncertain<Float>, l: Uncertain<Float>, x: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawQ0 = rm_measured_f32(value: q0.value, std_dev: q0.stdDev)
    let rawQ1 = rm_measured_f32(value: q1.value, std_dev: q1.stdDev)
    let rawQ2 = rm_measured_f32(value: q2.value, std_dev: q2.stdDev)
    let rawQ3 = rm_measured_f32(value: q3.value, std_dev: q3.stdDev)
    let rawQ4 = rm_measured_f32(value: q4.value, std_dev: q4.stdDev)
    let rawQ5 = rm_measured_f32(value: q5.value, std_dev: q5.stdDev)
    let rawM = rm_measured_f32(value: m.value, std_dev: m.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured_f32(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_couple_f32_u(rawQ0, rawQ1, rawQ2, rawQ3, rawQ4, rawQ5, rawM, rawA, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_forces_linear_f32_u`.
public func sectionForcesLinearUncertain(q0: Uncertain<Float>, q1: Uncertain<Float>, q2: Uncertain<Float>, q3: Uncertain<Float>, q4: Uncertain<Float>, q5: Uncertain<Float>, w1: Uncertain<Float>, w2: Uncertain<Float>, a: Uncertain<Float>, b: Uncertain<Float>, l: Uncertain<Float>, x: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawQ0 = rm_measured_f32(value: q0.value, std_dev: q0.stdDev)
    let rawQ1 = rm_measured_f32(value: q1.value, std_dev: q1.stdDev)
    let rawQ2 = rm_measured_f32(value: q2.value, std_dev: q2.stdDev)
    let rawQ3 = rm_measured_f32(value: q3.value, std_dev: q3.stdDev)
    let rawQ4 = rm_measured_f32(value: q4.value, std_dev: q4.stdDev)
    let rawQ5 = rm_measured_f32(value: q5.value, std_dev: q5.stdDev)
    let rawW1 = rm_measured_f32(value: w1.value, std_dev: w1.stdDev)
    let rawW2 = rm_measured_f32(value: w2.value, std_dev: w2.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawB = rm_measured_f32(value: b.value, std_dev: b.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured_f32(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_linear_f32_u(rawQ0, rawQ1, rawQ2, rawQ3, rawQ4, rawQ5, rawW1, rawW2, rawA, rawB, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_deflection_point_f32_u`.
public func sectionDeflectionPointUncertain(d0: Uncertain<Float>, d1: Uncertain<Float>, d2: Uncertain<Float>, d3: Uncertain<Float>, d4: Uncertain<Float>, d5: Uncertain<Float>, e: Uncertain<Float>, i: Uncertain<Float>, p: Uncertain<Float>, a: Uncertain<Float>, l: Uncertain<Float>, x: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawD0 = rm_measured_f32(value: d0.value, std_dev: d0.stdDev)
    let rawD1 = rm_measured_f32(value: d1.value, std_dev: d1.stdDev)
    let rawD2 = rm_measured_f32(value: d2.value, std_dev: d2.stdDev)
    let rawD3 = rm_measured_f32(value: d3.value, std_dev: d3.stdDev)
    let rawD4 = rm_measured_f32(value: d4.value, std_dev: d4.stdDev)
    let rawD5 = rm_measured_f32(value: d5.value, std_dev: d5.stdDev)
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawP = rm_measured_f32(value: p.value, std_dev: p.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured_f32(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_point_f32_u(rawD0, rawD1, rawD2, rawD3, rawD4, rawD5, rawE, rawI, rawP, rawA, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_deflection_couple_f32_u`.
public func sectionDeflectionCoupleUncertain(d0: Uncertain<Float>, d1: Uncertain<Float>, d2: Uncertain<Float>, d3: Uncertain<Float>, d4: Uncertain<Float>, d5: Uncertain<Float>, e: Uncertain<Float>, i: Uncertain<Float>, m: Uncertain<Float>, a: Uncertain<Float>, l: Uncertain<Float>, x: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawD0 = rm_measured_f32(value: d0.value, std_dev: d0.stdDev)
    let rawD1 = rm_measured_f32(value: d1.value, std_dev: d1.stdDev)
    let rawD2 = rm_measured_f32(value: d2.value, std_dev: d2.stdDev)
    let rawD3 = rm_measured_f32(value: d3.value, std_dev: d3.stdDev)
    let rawD4 = rm_measured_f32(value: d4.value, std_dev: d4.stdDev)
    let rawD5 = rm_measured_f32(value: d5.value, std_dev: d5.stdDev)
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawM = rm_measured_f32(value: m.value, std_dev: m.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured_f32(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_couple_f32_u(rawD0, rawD1, rawD2, rawD3, rawD4, rawD5, rawE, rawI, rawM, rawA, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_deflection_linear_f32_u`.
public func sectionDeflectionLinearUncertain(d0: Uncertain<Float>, d1: Uncertain<Float>, d2: Uncertain<Float>, d3: Uncertain<Float>, d4: Uncertain<Float>, d5: Uncertain<Float>, e: Uncertain<Float>, i: Uncertain<Float>, w1: Uncertain<Float>, w2: Uncertain<Float>, a: Uncertain<Float>, b: Uncertain<Float>, l: Uncertain<Float>, x: Uncertain<Float>) throws -> [Measured<Float>] {
    let rawD0 = rm_measured_f32(value: d0.value, std_dev: d0.stdDev)
    let rawD1 = rm_measured_f32(value: d1.value, std_dev: d1.stdDev)
    let rawD2 = rm_measured_f32(value: d2.value, std_dev: d2.stdDev)
    let rawD3 = rm_measured_f32(value: d3.value, std_dev: d3.stdDev)
    let rawD4 = rm_measured_f32(value: d4.value, std_dev: d4.stdDev)
    let rawD5 = rm_measured_f32(value: d5.value, std_dev: d5.stdDev)
    let rawE = rm_measured_f32(value: e.value, std_dev: e.stdDev)
    let rawI = rm_measured_f32(value: i.value, std_dev: i.stdDev)
    let rawW1 = rm_measured_f32(value: w1.value, std_dev: w1.stdDev)
    let rawW2 = rm_measured_f32(value: w2.value, std_dev: w2.stdDev)
    let rawA = rm_measured_f32(value: a.value, std_dev: a.stdDev)
    let rawB = rm_measured_f32(value: b.value, std_dev: b.stdDev)
    let rawL = rm_measured_f32(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured_f32(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_linear_f32_u(rawD0, rawD1, rawD2, rawD3, rawD4, rawD5, rawE, rawI, rawW1, rawW2, rawA, rawB, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}
