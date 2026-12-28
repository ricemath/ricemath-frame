// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
// Each call wraps one function of the C library.

import CRiceMathFrame

/// Calls `rm_frame_frame_local_stiffness_f32`.
public func frameLocalStiffness(e: Float, a: Float, i: Float, l: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_local_stiffness_f32(e, a, i, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame_global_stiffness_f32`.
public func frameGlobalStiffness(e: Float, a: Float, i: Float, start: [Float], end: [Float]) throws -> [Float] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Float](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_global_stiffness_f32(e, a, i, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_truss_global_stiffness_f32`.
public func trussGlobalStiffness(e: Float, a: Float, start: [Float], end: [Float]) throws -> [Float] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Float](repeating: 0, count: 16)
    var detail = rm_frame_error_detail()
    let code = rm_frame_truss_global_stiffness_f32(e, a, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_released_local_stiffness_f32`.
public func releasedLocalStiffness(e: Float, a: Float, i: Float, l: Float, release: Int32) throws -> [Float] {
    var out = [Float](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_released_local_stiffness_f32(e, a, i, l, release, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_released_fixed_end_f32`.
public func releasedFixedEnd(l: Float, fef: [Float], release: Int32) throws -> [Float] {
    try require(fef, count: 6, name: "fef")
    var out = [Float](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_released_fixed_end_f32(l, fef, release, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_local_load_f32`.
public func localLoad(qx: Float, qy: Float, start: [Float], end: [Float]) throws -> [Float] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_local_load_f32(qx, qy, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_projected_load_f32`.
public func projectedLoad(qy: Float, start: [Float], end: [Float]) throws -> [Float] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_projected_load_f32(qy, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_uniform_f32`.
public func fefUniform(w: Float, l: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_uniform_f32(w, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_partial_uniform_f32`.
public func fefPartialUniform(w: Float, a: Float, b: Float, l: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_partial_uniform_f32(w, a, b, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_point_f32`.
public func fefPoint(p: Float, a: Float, l: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_point_f32(p, a, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_couple_f32`.
public func fefCouple(m: Float, a: Float, l: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_couple_f32(m, a, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_linear_f32`.
public func fefLinear(w1: Float, w2: Float, a: Float, b: Float, l: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_linear_f32(w1, w2, a, b, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_axial_uniform_f32`.
public func fefAxialUniform(n: Float, l: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_axial_uniform_f32(n, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_axial_point_f32`.
public func fefAxialPoint(p: Float, a: Float, l: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_axial_point_f32(p, a, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_thermal_f32`.
public func fefThermal(e: Float, a: Float, i: Float, alpha: Float, dt: Float, dtGrad: Float, depth: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_thermal_f32(e, a, i, alpha, dt, dtGrad, depth, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_forces_f32`.
public func sectionForces(q: [Float], w: Float, n: Float, l: Float, x: Float) throws -> [Float] {
    try require(q, count: 6, name: "q")
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_f32(q, w, n, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_deflection_f32`.
public func sectionDeflection(d: [Float], e: Float, i: Float, w: Float, l: Float, x: Float) throws -> [Float] {
    try require(d, count: 6, name: "d")
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_f32(d, e, i, w, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_forces_point_f32`.
public func sectionForcesPoint(q: [Float], p: Float, a: Float, l: Float, x: Float) throws -> [Float] {
    try require(q, count: 6, name: "q")
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_point_f32(q, p, a, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_forces_linear_f32`.
public func sectionForcesLinear(q: [Float], w1: Float, w2: Float, a: Float, b: Float, l: Float, x: Float) throws -> [Float] {
    try require(q, count: 6, name: "q")
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_linear_f32(q, w1, w2, a, b, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_forces_couple_f32`.
public func sectionForcesCouple(q: [Float], m: Float, a: Float, l: Float, x: Float) throws -> [Float] {
    try require(q, count: 6, name: "q")
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_couple_f32(q, m, a, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_deflection_point_f32`.
public func sectionDeflectionPoint(d: [Float], e: Float, i: Float, p: Float, a: Float, l: Float, x: Float) throws -> [Float] {
    try require(d, count: 6, name: "d")
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_point_f32(d, e, i, p, a, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_deflection_couple_f32`.
public func sectionDeflectionCouple(d: [Float], e: Float, i: Float, m: Float, a: Float, l: Float, x: Float) throws -> [Float] {
    try require(d, count: 6, name: "d")
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_couple_f32(d, e, i, m, a, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_deflection_linear_f32`.
public func sectionDeflectionLinear(d: [Float], e: Float, i: Float, load: [Float], l: Float, x: Float) throws -> [Float] {
    try require(d, count: 6, name: "d")
    try require(load, count: 4, name: "load")
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_linear_f32(d, e, i, load, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_ldlt_solve_f32`.
public func ldltSolve(a: inout [Float], b: inout [Float], n: Int) throws {
    var detail = rm_frame_error_detail()
    let code = rm_frame_ldlt_solve_f32(&a, a.count, &b, n, &detail)
    try check(code, &detail)
}

/// Calls `rm_frame_frame3d_rotation_f32`.
public func frame3dRotation(start: [Float], end: [Float], up: [Float]) throws -> [Float] {
    try require(start, count: 3, name: "start")
    try require(end, count: 3, name: "end")
    try require(up, count: 3, name: "up")
    var out = [Float](repeating: 0, count: 9)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_rotation_f32(start, end, up, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame3d_local_stiffness_f32`.
public func frame3dLocalStiffness(e: Float, g: Float, area: Float, iy: Float, iz: Float, j: Float, l: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 144)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_local_stiffness_f32(e, g, area, iy, iz, j, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame3d_global_stiffness_f32`.
public func frame3dGlobalStiffness(e: Float, g: Float, area: Float, iy: Float, iz: Float, j: Float, start: [Float], end: [Float], up: [Float]) throws -> [Float] {
    try require(start, count: 3, name: "start")
    try require(end, count: 3, name: "end")
    try require(up, count: 3, name: "up")
    var out = [Float](repeating: 0, count: 144)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_global_stiffness_f32(e, g, area, iy, iz, j, start, end, up, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame3d_amplify_p_delta_af_f32`.
public func frame3dAmplifyPDeltaAf(firstOrder: Float, p: Float, pCr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_amplify_p_delta_af_f32(firstOrder, p, pCr, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_inclined_rotation_f32`.
public func inclinedRotation(cos: Float, sin: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 9)
    var detail = rm_frame_error_detail()
    let code = rm_frame_inclined_rotation_f32(cos, sin, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_inclined_restrain_f32`.
public func inclinedRestrain(k: inout [Float], f: inout [Float], n: Int, node: Int, cos: Float, sin: Float) throws {
    var detail = rm_frame_error_detail()
    let code = rm_frame_inclined_restrain_f32(&k, k.count, &f, n, node, cos, sin, &detail)
    try check(code, &detail)
}

/// Calls `rm_frame_inclined_restore_f32`.
public func inclinedRestore(v: inout [Float], n: Int, node: Int, cos: Float, sin: Float) throws {
    var detail = rm_frame_error_detail()
    let code = rm_frame_inclined_restore_f32(&v, n, node, cos, sin, &detail)
    try check(code, &detail)
}

/// Calls `rm_frame_half_bandwidth_f32`.
public func halfBandwidth(a: [Float], n: Int) throws -> Int {
    var out: Int = 0
    var detail = rm_frame_error_detail()
    let code = rm_frame_half_bandwidth_f32(a, a.count, n, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_band_from_dense_f32`.
public func bandFromDense(a: [Float], n: Int, bw: Int, band: inout [Float]) throws {
    var detail = rm_frame_error_detail()
    let code = rm_frame_band_from_dense_f32(a, a.count, n, bw, &band, band.count, &detail)
    try check(code, &detail)
}

/// Calls `rm_frame_band_ldlt_solve_f32`.
public func bandLdltSolve(band: inout [Float], bw: Int, b: inout [Float], n: Int) throws {
    var detail = rm_frame_error_detail()
    let code = rm_frame_band_ldlt_solve_f32(&band, band.count, bw, &b, n, &detail)
    try check(code, &detail)
}

/// Calls `rm_frame_frame_local_geometric_stiffness_f32`.
public func frameLocalGeometricStiffness(n: Float, l: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_local_geometric_stiffness_f32(n, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame_global_geometric_stiffness_f32`.
public func frameGlobalGeometricStiffness(n: Float, start: [Float], end: [Float]) throws -> [Float] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Float](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_global_geometric_stiffness_f32(n, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_timoshenko_local_stiffness_f32`.
public func timoshenkoLocalStiffness(e: Float, g: Float, a: Float, aShear: Float, i: Float, l: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_timoshenko_local_stiffness_f32(e, g, a, aShear, i, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_timoshenko_global_stiffness_f32`.
public func timoshenkoGlobalStiffness(e: Float, g: Float, a: Float, aShear: Float, i: Float, start: [Float], end: [Float]) throws -> [Float] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Float](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_timoshenko_global_stiffness_f32(e, g, a, aShear, i, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_spring_local_stiffness_f32`.
public func springLocalStiffness(e: Float, a: Float, i: Float, l: Float, k1: Float, k2: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_spring_local_stiffness_f32(e, a, i, l, k1, k2, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_spring_fixed_end_f32`.
public func springFixedEnd(e: Float, i: Float, l: Float, k1: Float, k2: Float, fef: [Float]) throws -> [Float] {
    try require(fef, count: 6, name: "fef")
    var out = [Float](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_spring_fixed_end_f32(e, i, l, k1, k2, fef, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_check_slices_f32`.
public func checkSlicesF32(n: Int, work: Int, disp: Int, react: Int) throws -> Int {
    var out: Int = 0
    var detail = rm_frame_error_detail()
    let code = rm_frame_check_slices_f32(n, work, disp, react, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_truss_check_f32`.
public func trussCheckF32(model: TrussF32) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_truss_check_f32(raw, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_frame_check_f32`.
public func frameCheckF32(model: FrameModelF32) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_frame_check_f32(raw, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_truss_solve_f32`.
public func trussSolve(model: TrussF32, work: inout [Float], disp: inout [Float], react: inout [Float]) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_truss_solve_f32(raw, &work, work.count, &disp, disp.count, &react, react.count, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_bar_forces_f32`.
public func barForces(model: TrussF32, disp: [Float], outLen: Int) throws -> [Float] {
    var out = [Float](repeating: 0, count: max(outLen, 0))
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_bar_forces_f32(raw, disp, disp.count, &out, outLen, &detail)
    }
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame_solve_f32`.
public func frameSolve(model: FrameModelF32, work: inout [Float], disp: inout [Float], react: inout [Float]) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_frame_solve_f32(raw, &work, work.count, &disp, disp.count, &react, react.count, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_member_end_forces_f32`.
public func memberEndForces(model: FrameModelF32, disp: [Float], outLen: Int) throws -> [Float] {
    let rowCount = max(outLen, 0)
    let rowsPointer = UnsafeMutablePointer<(Float, Float, Float, Float, Float, Float)>
        .allocate(capacity: max(rowCount, 1))
    rowsPointer.initialize(repeating: (0, 0, 0, 0, 0, 0), count: max(rowCount, 1))
    defer { rowsPointer.deallocate() }
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_member_end_forces_f32(raw, disp, disp.count, rowsPointer, outLen, &detail)
    }
    try check(code, &detail)
    return (0..<rowCount).flatMap { [rowsPointer[$0].0, rowsPointer[$0].1, rowsPointer[$0].2, rowsPointer[$0].3, rowsPointer[$0].4, rowsPointer[$0].5] }
}

/// Calls `rm_frame_frame_solve_with_axial_f32`.
public func frameSolveWithAxial(model: FrameModelF32, axial: [Float], work: inout [Float], disp: inout [Float], react: inout [Float]) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_frame_solve_with_axial_f32(raw, axial, axial.count, &work, work.count, &disp, disp.count, &react, react.count, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_frame_solve_prescribed_f32`.
public func frameSolvePrescribed(model: FrameModelF32, prescribed: [Float], work: inout [Float], disp: inout [Float], react: inout [Float]) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_frame_solve_prescribed_f32(raw, prescribed, prescribed.count, &work, work.count, &disp, disp.count, &react, react.count, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_truss_solve_imposed_f32`.
public func trussSolveImposed(model: TrussF32, strain: [Float], prescribed: [Float], work: inout [Float], disp: inout [Float], react: inout [Float]) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_truss_solve_imposed_f32(raw, strain, strain.count, prescribed, prescribed.count, &work, work.count, &disp, disp.count, &react, react.count, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_bar_forces_imposed_f32`.
public func barForcesImposed(model: TrussF32, strain: [Float], disp: [Float], outLen: Int) throws -> [Float] {
    var out = [Float](repeating: 0, count: max(outLen, 0))
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_bar_forces_imposed_f32(raw, strain, strain.count, disp, disp.count, &out, outLen, &detail)
    }
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame_solve_p_delta_f32`.
public func frameSolvePDelta(model: FrameModelF32, maxIter: Int, tol: Float, axial: inout [Float], work: inout [Float], disp: inout [Float], react: inout [Float]) throws -> Int {
    var iterations: Int = 0
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_frame_solve_p_delta_f32(raw, maxIter, tol, &axial, axial.count, &work, work.count, &disp, disp.count, &react, react.count, &iterations, &detail)
    }
    try check(code, &detail)
    return iterations
}
