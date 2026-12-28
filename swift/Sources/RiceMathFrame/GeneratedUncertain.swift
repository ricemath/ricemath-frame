// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
// Each call wraps one function of the C library.

import CRiceMathFrame

/// Calls `rm_frame_frame_local_stiffness_u`.
public func frameLocalStiffnessUncertain(e: Uncertain<Double>, a: Uncertain<Double>, i: Uncertain<Double>, l: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_local_stiffness_u(rawE, rawA, rawI, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_frame_local_geometric_stiffness_u`.
public func frameLocalGeometricStiffnessUncertain(n: Uncertain<Double>, l: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawN = rm_measured(value: n.value, std_dev: n.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_local_geometric_stiffness_u(rawN, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_released_local_stiffness_u`.
public func releasedLocalStiffnessUncertain(e: Uncertain<Double>, a: Uncertain<Double>, i: Uncertain<Double>, l: Uncertain<Double>, release: Int32) throws -> [Measured<Double>] {
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_released_local_stiffness_u(rawE, rawA, rawI, rawL, release, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_timoshenko_local_stiffness_u`.
public func timoshenkoLocalStiffnessUncertain(e: Uncertain<Double>, g: Uncertain<Double>, a: Uncertain<Double>, aShear: Uncertain<Double>, i: Uncertain<Double>, l: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawG = rm_measured(value: g.value, std_dev: g.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawAshear = rm_measured(value: aShear.value, std_dev: aShear.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_timoshenko_local_stiffness_u(rawE, rawG, rawA, rawAshear, rawI, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_spring_local_stiffness_u`.
public func springLocalStiffnessUncertain(e: Uncertain<Double>, a: Uncertain<Double>, i: Uncertain<Double>, l: Uncertain<Double>, k1: Uncertain<Double>, k2: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    let rawK1 = rm_measured(value: k1.value, std_dev: k1.stdDev)
    let rawK2 = rm_measured(value: k2.value, std_dev: k2.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_spring_local_stiffness_u(rawE, rawA, rawI, rawL, rawK1, rawK2, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_inclined_rotation_u`.
public func inclinedRotationUncertain(cos: Uncertain<Double>, sin: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawCos = rm_measured(value: cos.value, std_dev: cos.stdDev)
    let rawSin = rm_measured(value: sin.value, std_dev: sin.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 9)
    var detail = rm_frame_error_detail()
    let code = rm_frame_inclined_rotation_u(rawCos, rawSin, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_uniform_u`.
public func fefUniformUncertain(w: Uncertain<Double>, l: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawW = rm_measured(value: w.value, std_dev: w.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_uniform_u(rawW, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_partial_uniform_u`.
public func fefPartialUniformUncertain(w: Uncertain<Double>, a: Uncertain<Double>, b: Uncertain<Double>, l: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawW = rm_measured(value: w.value, std_dev: w.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawB = rm_measured(value: b.value, std_dev: b.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_partial_uniform_u(rawW, rawA, rawB, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_point_u`.
public func fefPointUncertain(p: Uncertain<Double>, a: Uncertain<Double>, l: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawP = rm_measured(value: p.value, std_dev: p.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_point_u(rawP, rawA, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_couple_u`.
public func fefCoupleUncertain(m: Uncertain<Double>, a: Uncertain<Double>, l: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawM = rm_measured(value: m.value, std_dev: m.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_couple_u(rawM, rawA, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_linear_u`.
public func fefLinearUncertain(w1: Uncertain<Double>, w2: Uncertain<Double>, a: Uncertain<Double>, b: Uncertain<Double>, l: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawW1 = rm_measured(value: w1.value, std_dev: w1.stdDev)
    let rawW2 = rm_measured(value: w2.value, std_dev: w2.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawB = rm_measured(value: b.value, std_dev: b.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_linear_u(rawW1, rawW2, rawA, rawB, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_axial_uniform_u`.
public func fefAxialUniformUncertain(n: Uncertain<Double>, l: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawN = rm_measured(value: n.value, std_dev: n.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_axial_uniform_u(rawN, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_axial_point_u`.
public func fefAxialPointUncertain(p: Uncertain<Double>, a: Uncertain<Double>, l: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawP = rm_measured(value: p.value, std_dev: p.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_axial_point_u(rawP, rawA, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_fef_thermal_u`.
public func fefThermalUncertain(e: Uncertain<Double>, a: Uncertain<Double>, i: Uncertain<Double>, alpha: Uncertain<Double>, dt: Uncertain<Double>, dtGrad: Uncertain<Double>, depth: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawAlpha = rm_measured(value: alpha.value, std_dev: alpha.stdDev)
    let rawDt = rm_measured(value: dt.value, std_dev: dt.stdDev)
    let rawDtgrad = rm_measured(value: dtGrad.value, std_dev: dtGrad.stdDev)
    let rawDepth = rm_measured(value: depth.value, std_dev: depth.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_thermal_u(rawE, rawA, rawI, rawAlpha, rawDt, rawDtgrad, rawDepth, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_frame3d_local_stiffness_u`.
public func frame3dLocalStiffnessUncertain(e: Uncertain<Double>, g: Uncertain<Double>, area: Uncertain<Double>, iy: Uncertain<Double>, iz: Uncertain<Double>, j: Uncertain<Double>, l: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawG = rm_measured(value: g.value, std_dev: g.stdDev)
    let rawArea = rm_measured(value: area.value, std_dev: area.stdDev)
    let rawIy = rm_measured(value: iy.value, std_dev: iy.stdDev)
    let rawIz = rm_measured(value: iz.value, std_dev: iz.stdDev)
    let rawJ = rm_measured(value: j.value, std_dev: j.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 144)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_local_stiffness_u(rawE, rawG, rawArea, rawIy, rawIz, rawJ, rawL, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_frame3d_amplify_p_delta_af_u`.
public func frame3dAmplifyPDeltaAfUncertain(firstOrder: Uncertain<Double>, p: Uncertain<Double>, pCr: Uncertain<Double>) throws -> Measured<Double> {
    let rawFirstorder = rm_measured(value: firstOrder.value, std_dev: firstOrder.stdDev)
    let rawP = rm_measured(value: p.value, std_dev: p.stdDev)
    let rawPcr = rm_measured(value: pCr.value, std_dev: pCr.stdDev)
    var out = rm_measured_out()
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_amplify_p_delta_af_u(rawFirstorder, rawP, rawPcr, &out, &detail)
    try check(code, &detail)
    return Measured(value: out.value, stdDev: out.std_dev, note: Note(code: out.note))
}

/// Calls `rm_frame_frame_global_stiffness_u`.
public func frameGlobalStiffnessUncertain(e: Uncertain<Double>, a: Uncertain<Double>, i: Uncertain<Double>, s0: Uncertain<Double>, s1: Uncertain<Double>, t0: Uncertain<Double>, t1: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawS0 = rm_measured(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_global_stiffness_u(rawE, rawA, rawI, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_truss_global_stiffness_u`.
public func trussGlobalStiffnessUncertain(e: Uncertain<Double>, a: Uncertain<Double>, s0: Uncertain<Double>, s1: Uncertain<Double>, t0: Uncertain<Double>, t1: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawS0 = rm_measured(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 16)
    var detail = rm_frame_error_detail()
    let code = rm_frame_truss_global_stiffness_u(rawE, rawA, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_frame_global_geometric_stiffness_u`.
public func frameGlobalGeometricStiffnessUncertain(n: Uncertain<Double>, s0: Uncertain<Double>, s1: Uncertain<Double>, t0: Uncertain<Double>, t1: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawN = rm_measured(value: n.value, std_dev: n.stdDev)
    let rawS0 = rm_measured(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_global_geometric_stiffness_u(rawN, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_frame3d_global_stiffness_u`.
public func frame3dGlobalStiffnessUncertain(e: Uncertain<Double>, g: Uncertain<Double>, area: Uncertain<Double>, iy: Uncertain<Double>, iz: Uncertain<Double>, j: Uncertain<Double>, s0: Uncertain<Double>, s1: Uncertain<Double>, s2: Uncertain<Double>, t0: Uncertain<Double>, t1: Uncertain<Double>, t2: Uncertain<Double>, u0: Uncertain<Double>, u1: Uncertain<Double>, u2: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawG = rm_measured(value: g.value, std_dev: g.stdDev)
    let rawArea = rm_measured(value: area.value, std_dev: area.stdDev)
    let rawIy = rm_measured(value: iy.value, std_dev: iy.stdDev)
    let rawIz = rm_measured(value: iz.value, std_dev: iz.stdDev)
    let rawJ = rm_measured(value: j.value, std_dev: j.stdDev)
    let rawS0 = rm_measured(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured(value: s1.value, std_dev: s1.stdDev)
    let rawS2 = rm_measured(value: s2.value, std_dev: s2.stdDev)
    let rawT0 = rm_measured(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured(value: t1.value, std_dev: t1.stdDev)
    let rawT2 = rm_measured(value: t2.value, std_dev: t2.stdDev)
    let rawU0 = rm_measured(value: u0.value, std_dev: u0.stdDev)
    let rawU1 = rm_measured(value: u1.value, std_dev: u1.stdDev)
    let rawU2 = rm_measured(value: u2.value, std_dev: u2.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 144)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_global_stiffness_u(rawE, rawG, rawArea, rawIy, rawIz, rawJ, rawS0, rawS1, rawS2, rawT0, rawT1, rawT2, rawU0, rawU1, rawU2, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_local_load_u`.
public func localLoadUncertain(qx: Uncertain<Double>, qy: Uncertain<Double>, s0: Uncertain<Double>, s1: Uncertain<Double>, t0: Uncertain<Double>, t1: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawQx = rm_measured(value: qx.value, std_dev: qx.stdDev)
    let rawQy = rm_measured(value: qy.value, std_dev: qy.stdDev)
    let rawS0 = rm_measured(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_local_load_u(rawQx, rawQy, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_projected_load_u`.
public func projectedLoadUncertain(qy: Uncertain<Double>, s0: Uncertain<Double>, s1: Uncertain<Double>, t0: Uncertain<Double>, t1: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawQy = rm_measured(value: qy.value, std_dev: qy.stdDev)
    let rawS0 = rm_measured(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_projected_load_u(rawQy, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_timoshenko_global_stiffness_u`.
public func timoshenkoGlobalStiffnessUncertain(e: Uncertain<Double>, g: Uncertain<Double>, a: Uncertain<Double>, aShear: Uncertain<Double>, i: Uncertain<Double>, s0: Uncertain<Double>, s1: Uncertain<Double>, t0: Uncertain<Double>, t1: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawG = rm_measured(value: g.value, std_dev: g.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawAshear = rm_measured(value: aShear.value, std_dev: aShear.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawS0 = rm_measured(value: s0.value, std_dev: s0.stdDev)
    let rawS1 = rm_measured(value: s1.value, std_dev: s1.stdDev)
    let rawT0 = rm_measured(value: t0.value, std_dev: t0.stdDev)
    let rawT1 = rm_measured(value: t1.value, std_dev: t1.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_timoshenko_global_stiffness_u(rawE, rawG, rawA, rawAshear, rawI, rawS0, rawS1, rawT0, rawT1, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_released_fixed_end_u`.
public func releasedFixedEndUncertain(l: Uncertain<Double>, f0: Uncertain<Double>, f1: Uncertain<Double>, f2: Uncertain<Double>, f3: Uncertain<Double>, f4: Uncertain<Double>, f5: Uncertain<Double>, release: Int32) throws -> [Measured<Double>] {
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    let rawF0 = rm_measured(value: f0.value, std_dev: f0.stdDev)
    let rawF1 = rm_measured(value: f1.value, std_dev: f1.stdDev)
    let rawF2 = rm_measured(value: f2.value, std_dev: f2.stdDev)
    let rawF3 = rm_measured(value: f3.value, std_dev: f3.stdDev)
    let rawF4 = rm_measured(value: f4.value, std_dev: f4.stdDev)
    let rawF5 = rm_measured(value: f5.value, std_dev: f5.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_released_fixed_end_u(rawL, rawF0, rawF1, rawF2, rawF3, rawF4, rawF5, release, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_spring_fixed_end_u`.
public func springFixedEndUncertain(e: Uncertain<Double>, i: Uncertain<Double>, l: Uncertain<Double>, k1: Uncertain<Double>, k2: Uncertain<Double>, f0: Uncertain<Double>, f1: Uncertain<Double>, f2: Uncertain<Double>, f3: Uncertain<Double>, f4: Uncertain<Double>, f5: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    let rawK1 = rm_measured(value: k1.value, std_dev: k1.stdDev)
    let rawK2 = rm_measured(value: k2.value, std_dev: k2.stdDev)
    let rawF0 = rm_measured(value: f0.value, std_dev: f0.stdDev)
    let rawF1 = rm_measured(value: f1.value, std_dev: f1.stdDev)
    let rawF2 = rm_measured(value: f2.value, std_dev: f2.stdDev)
    let rawF3 = rm_measured(value: f3.value, std_dev: f3.stdDev)
    let rawF4 = rm_measured(value: f4.value, std_dev: f4.stdDev)
    let rawF5 = rm_measured(value: f5.value, std_dev: f5.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_spring_fixed_end_u(rawE, rawI, rawL, rawK1, rawK2, rawF0, rawF1, rawF2, rawF3, rawF4, rawF5, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_forces_u`.
public func sectionForcesUncertain(q0: Uncertain<Double>, q1: Uncertain<Double>, q2: Uncertain<Double>, q3: Uncertain<Double>, q4: Uncertain<Double>, q5: Uncertain<Double>, w: Uncertain<Double>, n: Uncertain<Double>, l: Uncertain<Double>, x: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawQ0 = rm_measured(value: q0.value, std_dev: q0.stdDev)
    let rawQ1 = rm_measured(value: q1.value, std_dev: q1.stdDev)
    let rawQ2 = rm_measured(value: q2.value, std_dev: q2.stdDev)
    let rawQ3 = rm_measured(value: q3.value, std_dev: q3.stdDev)
    let rawQ4 = rm_measured(value: q4.value, std_dev: q4.stdDev)
    let rawQ5 = rm_measured(value: q5.value, std_dev: q5.stdDev)
    let rawW = rm_measured(value: w.value, std_dev: w.stdDev)
    let rawN = rm_measured(value: n.value, std_dev: n.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_u(rawQ0, rawQ1, rawQ2, rawQ3, rawQ4, rawQ5, rawW, rawN, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_deflection_u`.
public func sectionDeflectionUncertain(d0: Uncertain<Double>, d1: Uncertain<Double>, d2: Uncertain<Double>, d3: Uncertain<Double>, d4: Uncertain<Double>, d5: Uncertain<Double>, e: Uncertain<Double>, i: Uncertain<Double>, w: Uncertain<Double>, l: Uncertain<Double>, x: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawD0 = rm_measured(value: d0.value, std_dev: d0.stdDev)
    let rawD1 = rm_measured(value: d1.value, std_dev: d1.stdDev)
    let rawD2 = rm_measured(value: d2.value, std_dev: d2.stdDev)
    let rawD3 = rm_measured(value: d3.value, std_dev: d3.stdDev)
    let rawD4 = rm_measured(value: d4.value, std_dev: d4.stdDev)
    let rawD5 = rm_measured(value: d5.value, std_dev: d5.stdDev)
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawW = rm_measured(value: w.value, std_dev: w.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_u(rawD0, rawD1, rawD2, rawD3, rawD4, rawD5, rawE, rawI, rawW, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_forces_point_u`.
public func sectionForcesPointUncertain(q0: Uncertain<Double>, q1: Uncertain<Double>, q2: Uncertain<Double>, q3: Uncertain<Double>, q4: Uncertain<Double>, q5: Uncertain<Double>, p: Uncertain<Double>, a: Uncertain<Double>, l: Uncertain<Double>, x: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawQ0 = rm_measured(value: q0.value, std_dev: q0.stdDev)
    let rawQ1 = rm_measured(value: q1.value, std_dev: q1.stdDev)
    let rawQ2 = rm_measured(value: q2.value, std_dev: q2.stdDev)
    let rawQ3 = rm_measured(value: q3.value, std_dev: q3.stdDev)
    let rawQ4 = rm_measured(value: q4.value, std_dev: q4.stdDev)
    let rawQ5 = rm_measured(value: q5.value, std_dev: q5.stdDev)
    let rawP = rm_measured(value: p.value, std_dev: p.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_point_u(rawQ0, rawQ1, rawQ2, rawQ3, rawQ4, rawQ5, rawP, rawA, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_forces_couple_u`.
public func sectionForcesCoupleUncertain(q0: Uncertain<Double>, q1: Uncertain<Double>, q2: Uncertain<Double>, q3: Uncertain<Double>, q4: Uncertain<Double>, q5: Uncertain<Double>, m: Uncertain<Double>, a: Uncertain<Double>, l: Uncertain<Double>, x: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawQ0 = rm_measured(value: q0.value, std_dev: q0.stdDev)
    let rawQ1 = rm_measured(value: q1.value, std_dev: q1.stdDev)
    let rawQ2 = rm_measured(value: q2.value, std_dev: q2.stdDev)
    let rawQ3 = rm_measured(value: q3.value, std_dev: q3.stdDev)
    let rawQ4 = rm_measured(value: q4.value, std_dev: q4.stdDev)
    let rawQ5 = rm_measured(value: q5.value, std_dev: q5.stdDev)
    let rawM = rm_measured(value: m.value, std_dev: m.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_couple_u(rawQ0, rawQ1, rawQ2, rawQ3, rawQ4, rawQ5, rawM, rawA, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_forces_linear_u`.
public func sectionForcesLinearUncertain(q0: Uncertain<Double>, q1: Uncertain<Double>, q2: Uncertain<Double>, q3: Uncertain<Double>, q4: Uncertain<Double>, q5: Uncertain<Double>, w1: Uncertain<Double>, w2: Uncertain<Double>, a: Uncertain<Double>, b: Uncertain<Double>, l: Uncertain<Double>, x: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawQ0 = rm_measured(value: q0.value, std_dev: q0.stdDev)
    let rawQ1 = rm_measured(value: q1.value, std_dev: q1.stdDev)
    let rawQ2 = rm_measured(value: q2.value, std_dev: q2.stdDev)
    let rawQ3 = rm_measured(value: q3.value, std_dev: q3.stdDev)
    let rawQ4 = rm_measured(value: q4.value, std_dev: q4.stdDev)
    let rawQ5 = rm_measured(value: q5.value, std_dev: q5.stdDev)
    let rawW1 = rm_measured(value: w1.value, std_dev: w1.stdDev)
    let rawW2 = rm_measured(value: w2.value, std_dev: w2.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawB = rm_measured(value: b.value, std_dev: b.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_linear_u(rawQ0, rawQ1, rawQ2, rawQ3, rawQ4, rawQ5, rawW1, rawW2, rawA, rawB, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_deflection_point_u`.
public func sectionDeflectionPointUncertain(d0: Uncertain<Double>, d1: Uncertain<Double>, d2: Uncertain<Double>, d3: Uncertain<Double>, d4: Uncertain<Double>, d5: Uncertain<Double>, e: Uncertain<Double>, i: Uncertain<Double>, p: Uncertain<Double>, a: Uncertain<Double>, l: Uncertain<Double>, x: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawD0 = rm_measured(value: d0.value, std_dev: d0.stdDev)
    let rawD1 = rm_measured(value: d1.value, std_dev: d1.stdDev)
    let rawD2 = rm_measured(value: d2.value, std_dev: d2.stdDev)
    let rawD3 = rm_measured(value: d3.value, std_dev: d3.stdDev)
    let rawD4 = rm_measured(value: d4.value, std_dev: d4.stdDev)
    let rawD5 = rm_measured(value: d5.value, std_dev: d5.stdDev)
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawP = rm_measured(value: p.value, std_dev: p.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_point_u(rawD0, rawD1, rawD2, rawD3, rawD4, rawD5, rawE, rawI, rawP, rawA, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_deflection_couple_u`.
public func sectionDeflectionCoupleUncertain(d0: Uncertain<Double>, d1: Uncertain<Double>, d2: Uncertain<Double>, d3: Uncertain<Double>, d4: Uncertain<Double>, d5: Uncertain<Double>, e: Uncertain<Double>, i: Uncertain<Double>, m: Uncertain<Double>, a: Uncertain<Double>, l: Uncertain<Double>, x: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawD0 = rm_measured(value: d0.value, std_dev: d0.stdDev)
    let rawD1 = rm_measured(value: d1.value, std_dev: d1.stdDev)
    let rawD2 = rm_measured(value: d2.value, std_dev: d2.stdDev)
    let rawD3 = rm_measured(value: d3.value, std_dev: d3.stdDev)
    let rawD4 = rm_measured(value: d4.value, std_dev: d4.stdDev)
    let rawD5 = rm_measured(value: d5.value, std_dev: d5.stdDev)
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawM = rm_measured(value: m.value, std_dev: m.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_couple_u(rawD0, rawD1, rawD2, rawD3, rawD4, rawD5, rawE, rawI, rawM, rawA, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}

/// Calls `rm_frame_section_deflection_linear_u`.
public func sectionDeflectionLinearUncertain(d0: Uncertain<Double>, d1: Uncertain<Double>, d2: Uncertain<Double>, d3: Uncertain<Double>, d4: Uncertain<Double>, d5: Uncertain<Double>, e: Uncertain<Double>, i: Uncertain<Double>, w1: Uncertain<Double>, w2: Uncertain<Double>, a: Uncertain<Double>, b: Uncertain<Double>, l: Uncertain<Double>, x: Uncertain<Double>) throws -> [Measured<Double>] {
    let rawD0 = rm_measured(value: d0.value, std_dev: d0.stdDev)
    let rawD1 = rm_measured(value: d1.value, std_dev: d1.stdDev)
    let rawD2 = rm_measured(value: d2.value, std_dev: d2.stdDev)
    let rawD3 = rm_measured(value: d3.value, std_dev: d3.stdDev)
    let rawD4 = rm_measured(value: d4.value, std_dev: d4.stdDev)
    let rawD5 = rm_measured(value: d5.value, std_dev: d5.stdDev)
    let rawE = rm_measured(value: e.value, std_dev: e.stdDev)
    let rawI = rm_measured(value: i.value, std_dev: i.stdDev)
    let rawW1 = rm_measured(value: w1.value, std_dev: w1.stdDev)
    let rawW2 = rm_measured(value: w2.value, std_dev: w2.stdDev)
    let rawA = rm_measured(value: a.value, std_dev: a.stdDev)
    let rawB = rm_measured(value: b.value, std_dev: b.stdDev)
    let rawL = rm_measured(value: l.value, std_dev: l.stdDev)
    let rawX = rm_measured(value: x.value, std_dev: x.stdDev)
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_linear_u(rawD0, rawD1, rawD2, rawD3, rawD4, rawD5, rawE, rawI, rawW1, rawW2, rawA, rawB, rawL, rawX, &out, &detail)
    try check(code, &detail)
    return out.map { Measured(value: $0.value, stdDev: $0.std_dev, note: Note(code: $0.note)) }
}
