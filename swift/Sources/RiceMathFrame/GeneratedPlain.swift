// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
// Each call wraps one function of the C library.

import CRiceMathFrame

/// Calls `rm_frame_frame_local_stiffness`.
public func frameLocalStiffness(e: Double, a: Double, i: Double, l: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_local_stiffness(e, a, i, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame_global_stiffness`.
public func frameGlobalStiffness(e: Double, a: Double, i: Double, start: [Double], end: [Double]) throws -> [Double] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Double](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_global_stiffness(e, a, i, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_truss_global_stiffness`.
public func trussGlobalStiffness(e: Double, a: Double, start: [Double], end: [Double]) throws -> [Double] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Double](repeating: 0, count: 16)
    var detail = rm_frame_error_detail()
    let code = rm_frame_truss_global_stiffness(e, a, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_released_local_stiffness`.
public func releasedLocalStiffness(e: Double, a: Double, i: Double, l: Double, release: Int32) throws -> [Double] {
    var out = [Double](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_released_local_stiffness(e, a, i, l, release, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_released_fixed_end`.
public func releasedFixedEnd(l: Double, fef: [Double], release: Int32) throws -> [Double] {
    try require(fef, count: 6, name: "fef")
    var out = [Double](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_released_fixed_end(l, fef, release, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_local_load`.
public func localLoad(qx: Double, qy: Double, start: [Double], end: [Double]) throws -> [Double] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_local_load(qx, qy, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_projected_load`.
public func projectedLoad(qy: Double, start: [Double], end: [Double]) throws -> [Double] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_projected_load(qy, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_uniform`.
public func fefUniform(w: Double, l: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_uniform(w, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_partial_uniform`.
public func fefPartialUniform(w: Double, a: Double, b: Double, l: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_partial_uniform(w, a, b, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_point`.
public func fefPoint(p: Double, a: Double, l: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_point(p, a, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_couple`.
public func fefCouple(m: Double, a: Double, l: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_couple(m, a, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_linear`.
public func fefLinear(w1: Double, w2: Double, a: Double, b: Double, l: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_linear(w1, w2, a, b, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_axial_uniform`.
public func fefAxialUniform(n: Double, l: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_axial_uniform(n, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_axial_point`.
public func fefAxialPoint(p: Double, a: Double, l: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_axial_point(p, a, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_fef_thermal`.
public func fefThermal(e: Double, a: Double, i: Double, alpha: Double, dt: Double, dtGrad: Double, depth: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_fef_thermal(e, a, i, alpha, dt, dtGrad, depth, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_forces`.
public func sectionForces(q: [Double], w: Double, n: Double, l: Double, x: Double) throws -> [Double] {
    try require(q, count: 6, name: "q")
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces(q, w, n, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_deflection`.
public func sectionDeflection(d: [Double], e: Double, i: Double, w: Double, l: Double, x: Double) throws -> [Double] {
    try require(d, count: 6, name: "d")
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection(d, e, i, w, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_forces_point`.
public func sectionForcesPoint(q: [Double], p: Double, a: Double, l: Double, x: Double) throws -> [Double] {
    try require(q, count: 6, name: "q")
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_point(q, p, a, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_forces_linear`.
public func sectionForcesLinear(q: [Double], w1: Double, w2: Double, a: Double, b: Double, l: Double, x: Double) throws -> [Double] {
    try require(q, count: 6, name: "q")
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_linear(q, w1, w2, a, b, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_forces_couple`.
public func sectionForcesCouple(q: [Double], m: Double, a: Double, l: Double, x: Double) throws -> [Double] {
    try require(q, count: 6, name: "q")
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_forces_couple(q, m, a, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_deflection_point`.
public func sectionDeflectionPoint(d: [Double], e: Double, i: Double, p: Double, a: Double, l: Double, x: Double) throws -> [Double] {
    try require(d, count: 6, name: "d")
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_point(d, e, i, p, a, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_deflection_couple`.
public func sectionDeflectionCouple(d: [Double], e: Double, i: Double, m: Double, a: Double, l: Double, x: Double) throws -> [Double] {
    try require(d, count: 6, name: "d")
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_couple(d, e, i, m, a, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_section_deflection_linear`.
public func sectionDeflectionLinear(d: [Double], e: Double, i: Double, load: [Double], l: Double, x: Double) throws -> [Double] {
    try require(d, count: 6, name: "d")
    try require(load, count: 4, name: "load")
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_frame_error_detail()
    let code = rm_frame_section_deflection_linear(d, e, i, load, l, x, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_ldlt_solve`.
public func ldltSolve(a: inout [Double], b: inout [Double], n: Int) throws {
    var detail = rm_frame_error_detail()
    let code = rm_frame_ldlt_solve(&a, a.count, &b, n, &detail)
    try check(code, &detail)
}

/// Calls `rm_frame_frame3d_rotation`.
public func frame3dRotation(start: [Double], end: [Double], up: [Double]) throws -> [Double] {
    try require(start, count: 3, name: "start")
    try require(end, count: 3, name: "end")
    try require(up, count: 3, name: "up")
    var out = [Double](repeating: 0, count: 9)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_rotation(start, end, up, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame3d_local_stiffness`.
public func frame3dLocalStiffness(e: Double, g: Double, area: Double, iy: Double, iz: Double, j: Double, l: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 144)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_local_stiffness(e, g, area, iy, iz, j, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame3d_global_stiffness`.
public func frame3dGlobalStiffness(e: Double, g: Double, area: Double, iy: Double, iz: Double, j: Double, start: [Double], end: [Double], up: [Double]) throws -> [Double] {
    try require(start, count: 3, name: "start")
    try require(end, count: 3, name: "end")
    try require(up, count: 3, name: "up")
    var out = [Double](repeating: 0, count: 144)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_global_stiffness(e, g, area, iy, iz, j, start, end, up, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame3d_amplify_p_delta_af`.
public func frame3dAmplifyPDeltaAf(firstOrder: Double, p: Double, pCr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame3d_amplify_p_delta_af(firstOrder, p, pCr, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_inclined_rotation`.
public func inclinedRotation(cos: Double, sin: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 9)
    var detail = rm_frame_error_detail()
    let code = rm_frame_inclined_rotation(cos, sin, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_inclined_restrain`.
public func inclinedRestrain(k: inout [Double], f: inout [Double], n: Int, node: Int, cos: Double, sin: Double) throws {
    var detail = rm_frame_error_detail()
    let code = rm_frame_inclined_restrain(&k, k.count, &f, n, node, cos, sin, &detail)
    try check(code, &detail)
}

/// Calls `rm_frame_inclined_restore`.
public func inclinedRestore(v: inout [Double], n: Int, node: Int, cos: Double, sin: Double) throws {
    var detail = rm_frame_error_detail()
    let code = rm_frame_inclined_restore(&v, n, node, cos, sin, &detail)
    try check(code, &detail)
}

/// Calls `rm_frame_half_bandwidth`.
public func halfBandwidth(a: [Double], n: Int) throws -> Int {
    var out: Int = 0
    var detail = rm_frame_error_detail()
    let code = rm_frame_half_bandwidth(a, a.count, n, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_band_from_dense`.
public func bandFromDense(a: [Double], n: Int, bw: Int, band: inout [Double]) throws {
    var detail = rm_frame_error_detail()
    let code = rm_frame_band_from_dense(a, a.count, n, bw, &band, band.count, &detail)
    try check(code, &detail)
}

/// Calls `rm_frame_band_ldlt_solve`.
public func bandLdltSolve(band: inout [Double], bw: Int, b: inout [Double], n: Int) throws {
    var detail = rm_frame_error_detail()
    let code = rm_frame_band_ldlt_solve(&band, band.count, bw, &b, n, &detail)
    try check(code, &detail)
}

/// Calls `rm_frame_work_len`.
public func workLen(n: Int) throws -> Int {
    var out: Int = 0
    var detail = rm_frame_error_detail()
    let code = rm_frame_work_len(n, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame_local_geometric_stiffness`.
public func frameLocalGeometricStiffness(n: Double, l: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_local_geometric_stiffness(n, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame_global_geometric_stiffness`.
public func frameGlobalGeometricStiffness(n: Double, start: [Double], end: [Double]) throws -> [Double] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Double](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_frame_global_geometric_stiffness(n, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_timoshenko_local_stiffness`.
public func timoshenkoLocalStiffness(e: Double, g: Double, a: Double, aShear: Double, i: Double, l: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_timoshenko_local_stiffness(e, g, a, aShear, i, l, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_timoshenko_global_stiffness`.
public func timoshenkoGlobalStiffness(e: Double, g: Double, a: Double, aShear: Double, i: Double, start: [Double], end: [Double]) throws -> [Double] {
    try require(start, count: 2, name: "start")
    try require(end, count: 2, name: "end")
    var out = [Double](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_timoshenko_global_stiffness(e, g, a, aShear, i, start, end, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_spring_local_stiffness`.
public func springLocalStiffness(e: Double, a: Double, i: Double, l: Double, k1: Double, k2: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 36)
    var detail = rm_frame_error_detail()
    let code = rm_frame_spring_local_stiffness(e, a, i, l, k1, k2, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_spring_fixed_end`.
public func springFixedEnd(e: Double, i: Double, l: Double, k1: Double, k2: Double, fef: [Double]) throws -> [Double] {
    try require(fef, count: 6, name: "fef")
    var out = [Double](repeating: 0, count: 6)
    var detail = rm_frame_error_detail()
    let code = rm_frame_spring_fixed_end(e, i, l, k1, k2, fef, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_check_slices`.
public func checkSlices(n: Int, work: Int, disp: Int, react: Int) throws -> Int {
    var out: Int = 0
    var detail = rm_frame_error_detail()
    let code = rm_frame_check_slices(n, work, disp, react, &out, &detail)
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_truss_check`.
public func trussCheck(model: Truss) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_truss_check(raw, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_frame_check`.
public func frameCheck(model: FrameModel) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_frame_check(raw, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_truss_solve`.
public func trussSolve(model: Truss, work: inout [Double], disp: inout [Double], react: inout [Double]) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_truss_solve(raw, &work, work.count, &disp, disp.count, &react, react.count, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_bar_forces`.
public func barForces(model: Truss, disp: [Double], outLen: Int) throws -> [Double] {
    var out = [Double](repeating: 0, count: max(outLen, 0))
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_bar_forces(raw, disp, disp.count, &out, outLen, &detail)
    }
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame_solve`.
public func frameSolve(model: FrameModel, work: inout [Double], disp: inout [Double], react: inout [Double]) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_frame_solve(raw, &work, work.count, &disp, disp.count, &react, react.count, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_member_end_forces`.
public func memberEndForces(model: FrameModel, disp: [Double], outLen: Int) throws -> [Double] {
    let rowCount = max(outLen, 0)
    let rowsPointer = UnsafeMutablePointer<(Double, Double, Double, Double, Double, Double)>
        .allocate(capacity: max(rowCount, 1))
    rowsPointer.initialize(repeating: (0, 0, 0, 0, 0, 0), count: max(rowCount, 1))
    defer { rowsPointer.deallocate() }
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_member_end_forces(raw, disp, disp.count, rowsPointer, outLen, &detail)
    }
    try check(code, &detail)
    return (0..<rowCount).flatMap { [rowsPointer[$0].0, rowsPointer[$0].1, rowsPointer[$0].2, rowsPointer[$0].3, rowsPointer[$0].4, rowsPointer[$0].5] }
}

/// Calls `rm_frame_frame_solve_with_axial`.
public func frameSolveWithAxial(model: FrameModel, axial: [Double], work: inout [Double], disp: inout [Double], react: inout [Double]) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_frame_solve_with_axial(raw, axial, axial.count, &work, work.count, &disp, disp.count, &react, react.count, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_frame_solve_prescribed`.
public func frameSolvePrescribed(model: FrameModel, prescribed: [Double], work: inout [Double], disp: inout [Double], react: inout [Double]) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_frame_solve_prescribed(raw, prescribed, prescribed.count, &work, work.count, &disp, disp.count, &react, react.count, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_truss_solve_imposed`.
public func trussSolveImposed(model: Truss, strain: [Double], prescribed: [Double], work: inout [Double], disp: inout [Double], react: inout [Double]) throws {
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_truss_solve_imposed(raw, strain, strain.count, prescribed, prescribed.count, &work, work.count, &disp, disp.count, &react, react.count, &detail)
    }
    try check(code, &detail)
}

/// Calls `rm_frame_bar_forces_imposed`.
public func barForcesImposed(model: Truss, strain: [Double], disp: [Double], outLen: Int) throws -> [Double] {
    var out = [Double](repeating: 0, count: max(outLen, 0))
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_bar_forces_imposed(raw, strain, strain.count, disp, disp.count, &out, outLen, &detail)
    }
    try check(code, &detail)
    return out
}

/// Calls `rm_frame_frame_solve_p_delta`.
public func frameSolvePDelta(model: FrameModel, maxIter: Int, tol: Double, axial: inout [Double], work: inout [Double], disp: inout [Double], react: inout [Double]) throws -> Int {
    var iterations: Int = 0
    var detail = rm_frame_error_detail()
    let code = try model.withRaw { raw in
        rm_frame_frame_solve_p_delta(raw, maxIter, tol, &axial, axial.count, &work, work.count, &disp, disp.count, &react, react.count, &iterations, &detail)
    }
    try check(code, &detail)
    return iterations
}
