// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
// The inputs come from the C reference program that the Java tests replay.

import RiceMathFrame

func replayAll(_ replay: Replay) throws {
    do {
        let out: [Double] = try frameLocalStiffness(e: 200.0, a: 1.0, i: 3.0, l: 4.0)
        try replay.compare("frame_local_stiffness", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try frameLocalStiffness(e: 200.0, a: 1.0, i: 3.0, l: 4.0)
        try replay.compare("frame_local_stiffness_f32", [out.map { Double($0) }])
    }
    do {
        let start: [Double] = [0.0, 0.0]
        let end: [Double] = [4.0, 0.0]
        let out: [Double] = try frameGlobalStiffness(e: 200.0, a: 1.0, i: 3.0, start: start, end: end)
        try replay.compare("frame_global_stiffness", [out.map { Double($0) }])
    }
    do {
        let start: [Float] = [0.0, 0.0]
        let end: [Float] = [4.0, 0.0]
        let out: [Float] = try frameGlobalStiffness(e: 200.0, a: 1.0, i: 3.0, start: start, end: end)
        try replay.compare("frame_global_stiffness_f32", [out.map { Double($0) }])
    }
    do {
        let start: [Double] = [0.0, 0.0]
        let end: [Double] = [4.0, 0.0]
        let out: [Double] = try trussGlobalStiffness(e: 200.0, a: 1.0, start: start, end: end)
        try replay.compare("truss_global_stiffness", [out.map { Double($0) }])
    }
    do {
        let start: [Float] = [0.0, 0.0]
        let end: [Float] = [4.0, 0.0]
        let out: [Float] = try trussGlobalStiffness(e: 200.0, a: 1.0, start: start, end: end)
        try replay.compare("truss_global_stiffness_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try releasedLocalStiffness(e: 200.0, a: 1.0, i: 3.0, l: 4.0, release: 2)
        try replay.compare("released_local_stiffness", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try releasedLocalStiffness(e: 200.0, a: 1.0, i: 3.0, l: 4.0, release: 2)
        try replay.compare("released_local_stiffness_f32", [out.map { Double($0) }])
    }
    do {
        let fef: [Double] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Double] = try releasedFixedEnd(l: 4.0, fef: fef, release: 2)
        try replay.compare("released_fixed_end", [out.map { Double($0) }])
    }
    do {
        let fef: [Float] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Float] = try releasedFixedEnd(l: 4.0, fef: fef, release: 2)
        try replay.compare("released_fixed_end_f32", [out.map { Double($0) }])
    }
    do {
        let start: [Double] = [0.0, 0.0]
        let end: [Double] = [4.0, 0.0]
        let out: [Double] = try localLoad(qx: 1.0, qy: 1.0, start: start, end: end)
        try replay.compare("local_load", [out.map { Double($0) }])
    }
    do {
        let start: [Float] = [0.0, 0.0]
        let end: [Float] = [4.0, 0.0]
        let out: [Float] = try localLoad(qx: 1.0, qy: 1.0, start: start, end: end)
        try replay.compare("local_load_f32", [out.map { Double($0) }])
    }
    do {
        let start: [Double] = [0.0, 0.0]
        let end: [Double] = [4.0, 0.0]
        let out: [Double] = try projectedLoad(qy: 1.0, start: start, end: end)
        try replay.compare("projected_load", [out.map { Double($0) }])
    }
    do {
        let start: [Float] = [0.0, 0.0]
        let end: [Float] = [4.0, 0.0]
        let out: [Float] = try projectedLoad(qy: 1.0, start: start, end: end)
        try replay.compare("projected_load_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try fefUniform(w: -2.0, l: 4.0)
        try replay.compare("fef_uniform", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try fefUniform(w: -2.0, l: 4.0)
        try replay.compare("fef_uniform_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try fefPartialUniform(w: -2.0, a: 1.0, b: 3.0, l: 4.0)
        try replay.compare("fef_partial_uniform", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try fefPartialUniform(w: -2.0, a: 1.0, b: 3.0, l: 4.0)
        try replay.compare("fef_partial_uniform_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try fefPoint(p: 1.0, a: 1.0, l: 4.0)
        try replay.compare("fef_point", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try fefPoint(p: 1.0, a: 1.0, l: 4.0)
        try replay.compare("fef_point_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try fefCouple(m: 1.0, a: 1.0, l: 4.0)
        try replay.compare("fef_couple", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try fefCouple(m: 1.0, a: 1.0, l: 4.0)
        try replay.compare("fef_couple_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try fefLinear(w1: -2.0, w2: -3.0, a: 1.0, b: 3.0, l: 4.0)
        try replay.compare("fef_linear", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try fefLinear(w1: -2.0, w2: -3.0, a: 1.0, b: 3.0, l: 4.0)
        try replay.compare("fef_linear_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try fefAxialUniform(n: 2.0, l: 4.0)
        try replay.compare("fef_axial_uniform", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try fefAxialUniform(n: 2.0, l: 4.0)
        try replay.compare("fef_axial_uniform_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try fefAxialPoint(p: 1.0, a: 1.0, l: 4.0)
        try replay.compare("fef_axial_point", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try fefAxialPoint(p: 1.0, a: 1.0, l: 4.0)
        try replay.compare("fef_axial_point_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try fefThermal(e: 200.0, a: 1.0, i: 3.0, alpha: 0.001, dt: 3.0, dtGrad: 2.0, depth: 2.0)
        try replay.compare("fef_thermal", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try fefThermal(e: 200.0, a: 1.0, i: 3.0, alpha: 0.001, dt: 3.0, dtGrad: 2.0, depth: 2.0)
        try replay.compare("fef_thermal_f32", [out.map { Double($0) }])
    }
    do {
        let q: [Double] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Double] = try sectionForces(q: q, w: -2.0, n: 2.0, l: 4.0, x: 2.0)
        try replay.compare("section_forces", [out.map { Double($0) }])
    }
    do {
        let q: [Float] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Float] = try sectionForces(q: q, w: -2.0, n: 2.0, l: 4.0, x: 2.0)
        try replay.compare("section_forces_f32", [out.map { Double($0) }])
    }
    do {
        let d: [Double] = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3]
        let out: [Double] = try sectionDeflection(d: d, e: 200.0, i: 3.0, w: -2.0, l: 4.0, x: 2.0)
        try replay.compare("section_deflection", [out.map { Double($0) }])
    }
    do {
        let d: [Float] = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3]
        let out: [Float] = try sectionDeflection(d: d, e: 200.0, i: 3.0, w: -2.0, l: 4.0, x: 2.0)
        try replay.compare("section_deflection_f32", [out.map { Double($0) }])
    }
    do {
        let q: [Double] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Double] = try sectionForcesPoint(q: q, p: 1.0, a: 1.0, l: 4.0, x: 2.0)
        try replay.compare("section_forces_point", [out.map { Double($0) }])
    }
    do {
        let q: [Float] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Float] = try sectionForcesPoint(q: q, p: 1.0, a: 1.0, l: 4.0, x: 2.0)
        try replay.compare("section_forces_point_f32", [out.map { Double($0) }])
    }
    do {
        let q: [Double] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Double] = try sectionForcesLinear(q: q, w1: -2.0, w2: -3.0, a: 1.0, b: 3.0, l: 4.0, x: 2.0)
        try replay.compare("section_forces_linear", [out.map { Double($0) }])
    }
    do {
        let q: [Float] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Float] = try sectionForcesLinear(q: q, w1: -2.0, w2: -3.0, a: 1.0, b: 3.0, l: 4.0, x: 2.0)
        try replay.compare("section_forces_linear_f32", [out.map { Double($0) }])
    }
    do {
        let q: [Double] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Double] = try sectionForcesCouple(q: q, m: 1.0, a: 1.0, l: 4.0, x: 2.0)
        try replay.compare("section_forces_couple", [out.map { Double($0) }])
    }
    do {
        let q: [Float] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Float] = try sectionForcesCouple(q: q, m: 1.0, a: 1.0, l: 4.0, x: 2.0)
        try replay.compare("section_forces_couple_f32", [out.map { Double($0) }])
    }
    do {
        let d: [Double] = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3]
        let out: [Double] = try sectionDeflectionPoint(d: d, e: 200.0, i: 3.0, p: 1.0, a: 1.0, l: 4.0, x: 2.0)
        try replay.compare("section_deflection_point", [out.map { Double($0) }])
    }
    do {
        let d: [Float] = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3]
        let out: [Float] = try sectionDeflectionPoint(d: d, e: 200.0, i: 3.0, p: 1.0, a: 1.0, l: 4.0, x: 2.0)
        try replay.compare("section_deflection_point_f32", [out.map { Double($0) }])
    }
    do {
        let d: [Double] = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3]
        let out: [Double] = try sectionDeflectionCouple(d: d, e: 200.0, i: 3.0, m: 1.0, a: 1.0, l: 4.0, x: 2.0)
        try replay.compare("section_deflection_couple", [out.map { Double($0) }])
    }
    do {
        let d: [Float] = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3]
        let out: [Float] = try sectionDeflectionCouple(d: d, e: 200.0, i: 3.0, m: 1.0, a: 1.0, l: 4.0, x: 2.0)
        try replay.compare("section_deflection_couple_f32", [out.map { Double($0) }])
    }
    do {
        let d: [Double] = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3]
        let load: [Double] = [-1.0, -2.0, 1.0, 3.0]
        let out: [Double] = try sectionDeflectionLinear(d: d, e: 200.0, i: 3.0, load: load, l: 4.0, x: 2.0)
        try replay.compare("section_deflection_linear", [out.map { Double($0) }])
    }
    do {
        let d: [Float] = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3]
        let load: [Float] = [-1.0, -2.0, 1.0, 3.0]
        let out: [Float] = try sectionDeflectionLinear(d: d, e: 200.0, i: 3.0, load: load, l: 4.0, x: 2.0)
        try replay.compare("section_deflection_linear_f32", [out.map { Double($0) }])
    }
    do {
        var a: [Double] = [4.0, 1.0, 1.0, 3.0]
        var b: [Double] = [1.0, 2.0]
        try ldltSolve(a: &a, b: &b, n: 2)
        try replay.compare("ldlt_solve", [a.map { Double($0) }, b.map { Double($0) }])
    }
    do {
        var a: [Float] = [4.0, 1.0, 1.0, 3.0]
        var b: [Float] = [1.0, 2.0]
        try ldltSolve(a: &a, b: &b, n: 2)
        try replay.compare("ldlt_solve_f32", [a.map { Double($0) }, b.map { Double($0) }])
    }
    do {
        let start: [Double] = [0.0, 0.0, 0.0]
        let end: [Double] = [4.0, 0.0, 0.0]
        let up: [Double] = [0.0, 0.0, 1.0]
        let out: [Double] = try frame3dRotation(start: start, end: end, up: up)
        try replay.compare("frame3d_rotation", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try frame3dLocalStiffness(e: 200.0, g: 80.0, area: 2.0, iy: 3.0, iz: 4.0, j: 1.0, l: 4.0)
        try replay.compare("frame3d_local_stiffness", [out.map { Double($0) }])
    }
    do {
        let start: [Double] = [0.0, 0.0, 0.0]
        let end: [Double] = [4.0, 0.0, 0.0]
        let up: [Double] = [0.0, 0.0, 1.0]
        let out: [Double] = try frame3dGlobalStiffness(e: 200.0, g: 80.0, area: 2.0, iy: 3.0, iz: 4.0, j: 1.0, start: start, end: end, up: up)
        try replay.compare("frame3d_global_stiffness", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try frame3dAmplifyPDeltaAf(firstOrder: 2.0, p: 1.0, pCr: 10.0)
        try replay.compare("frame3d_amplify_p_delta_af", [out.map { Double($0) }])
    }
    do {
        let start: [Float] = [0.0, 0.0, 0.0]
        let end: [Float] = [4.0, 0.0, 0.0]
        let up: [Float] = [0.0, 0.0, 1.0]
        let out: [Float] = try frame3dRotation(start: start, end: end, up: up)
        try replay.compare("frame3d_rotation_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try frame3dLocalStiffness(e: 200.0, g: 80.0, area: 2.0, iy: 3.0, iz: 4.0, j: 1.0, l: 4.0)
        try replay.compare("frame3d_local_stiffness_f32", [out.map { Double($0) }])
    }
    do {
        let start: [Float] = [0.0, 0.0, 0.0]
        let end: [Float] = [4.0, 0.0, 0.0]
        let up: [Float] = [0.0, 0.0, 1.0]
        let out: [Float] = try frame3dGlobalStiffness(e: 200.0, g: 80.0, area: 2.0, iy: 3.0, iz: 4.0, j: 1.0, start: start, end: end, up: up)
        try replay.compare("frame3d_global_stiffness_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try frame3dAmplifyPDeltaAf(firstOrder: 2.0, p: 1.0, pCr: 10.0)
        try replay.compare("frame3d_amplify_p_delta_af_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try inclinedRotation(cos: 0.6, sin: 0.8)
        try replay.compare("inclined_rotation", [out.map { Double($0) }])
    }
    do {
        var k: [Double] = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]
        var f: [Double] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        try inclinedRestrain(k: &k, f: &f, n: 6, node: 1, cos: 0.6, sin: 0.8)
        try replay.compare("inclined_restrain", [k.map { Double($0) }, f.map { Double($0) }])
    }
    do {
        var v: [Double] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        try inclinedRestore(v: &v, n: 6, node: 1, cos: 0.6, sin: 0.8)
        try replay.compare("inclined_restore", [v.map { Double($0) }])
    }
    do {
        let a: [Double] = [4.0, 1.0, 1.0, 3.0]
        let out: Int = try halfBandwidth(a: a, n: 2)
        try replay.compare("half_bandwidth", [[Double(out)]])
    }
    do {
        let a: [Double] = [4.0, 1.0, 1.0, 3.0]
        var band: [Double] = [4.0, 0.0, 3.0, 1.0]
        try bandFromDense(a: a, n: 2, bw: 1, band: &band)
        try replay.compare("band_from_dense", [band.map { Double($0) }])
    }
    do {
        var band: [Double] = [4.0, 0.0, 3.0, 1.0]
        var b: [Double] = [1.0, 2.0]
        try bandLdltSolve(band: &band, bw: 1, b: &b, n: 2)
        try replay.compare("band_ldlt_solve", [band.map { Double($0) }, b.map { Double($0) }])
    }
    do {
        let out: [Float] = try inclinedRotation(cos: 0.6, sin: 0.8)
        try replay.compare("inclined_rotation_f32", [out.map { Double($0) }])
    }
    do {
        var k: [Float] = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]
        var f: [Float] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        try inclinedRestrain(k: &k, f: &f, n: 6, node: 1, cos: 0.6, sin: 0.8)
        try replay.compare("inclined_restrain_f32", [k.map { Double($0) }, f.map { Double($0) }])
    }
    do {
        var v: [Float] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        try inclinedRestore(v: &v, n: 6, node: 1, cos: 0.6, sin: 0.8)
        try replay.compare("inclined_restore_f32", [v.map { Double($0) }])
    }
    do {
        let a: [Float] = [4.0, 1.0, 1.0, 3.0]
        let out: Int = try halfBandwidth(a: a, n: 2)
        try replay.compare("half_bandwidth_f32", [[Double(out)]])
    }
    do {
        let a: [Float] = [4.0, 1.0, 1.0, 3.0]
        var band: [Float] = [4.0, 0.0, 3.0, 1.0]
        try bandFromDense(a: a, n: 2, bw: 1, band: &band)
        try replay.compare("band_from_dense_f32", [band.map { Double($0) }])
    }
    do {
        var band: [Float] = [4.0, 0.0, 3.0, 1.0]
        var b: [Float] = [1.0, 2.0]
        try bandLdltSolve(band: &band, bw: 1, b: &b, n: 2)
        try replay.compare("band_ldlt_solve_f32", [band.map { Double($0) }, b.map { Double($0) }])
    }
    do {
        let out: Int = try workLen(n: 2)
        try replay.compare("work_len", [[Double(out)]])
    }
    do {
        let out: [Double] = try frameLocalGeometricStiffness(n: 2.0, l: 4.0)
        try replay.compare("frame_local_geometric_stiffness", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try frameLocalGeometricStiffness(n: 2.0, l: 4.0)
        try replay.compare("frame_local_geometric_stiffness_f32", [out.map { Double($0) }])
    }
    do {
        let start: [Double] = [0.0, 0.0]
        let end: [Double] = [4.0, 0.0]
        let out: [Double] = try frameGlobalGeometricStiffness(n: 2.0, start: start, end: end)
        try replay.compare("frame_global_geometric_stiffness", [out.map { Double($0) }])
    }
    do {
        let start: [Float] = [0.0, 0.0]
        let end: [Float] = [4.0, 0.0]
        let out: [Float] = try frameGlobalGeometricStiffness(n: 2.0, start: start, end: end)
        try replay.compare("frame_global_geometric_stiffness_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try timoshenkoLocalStiffness(e: 200.0, g: 80.0, a: 1.0, aShear: 1.0, i: 3.0, l: 4.0)
        try replay.compare("timoshenko_local_stiffness", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try timoshenkoLocalStiffness(e: 200.0, g: 80.0, a: 1.0, aShear: 1.0, i: 3.0, l: 4.0)
        try replay.compare("timoshenko_local_stiffness_f32", [out.map { Double($0) }])
    }
    do {
        let start: [Double] = [0.0, 0.0]
        let end: [Double] = [4.0, 0.0]
        let out: [Double] = try timoshenkoGlobalStiffness(e: 200.0, g: 80.0, a: 1.0, aShear: 1.0, i: 3.0, start: start, end: end)
        try replay.compare("timoshenko_global_stiffness", [out.map { Double($0) }])
    }
    do {
        let start: [Float] = [0.0, 0.0]
        let end: [Float] = [4.0, 0.0]
        let out: [Float] = try timoshenkoGlobalStiffness(e: 200.0, g: 80.0, a: 1.0, aShear: 1.0, i: 3.0, start: start, end: end)
        try replay.compare("timoshenko_global_stiffness_f32", [out.map { Double($0) }])
    }
    do {
        let out: [Double] = try springLocalStiffness(e: 200.0, a: 1.0, i: 3.0, l: 4.0, k1: 2.0, k2: 3.0)
        try replay.compare("spring_local_stiffness", [out.map { Double($0) }])
    }
    do {
        let out: [Float] = try springLocalStiffness(e: 200.0, a: 1.0, i: 3.0, l: 4.0, k1: 2.0, k2: 3.0)
        try replay.compare("spring_local_stiffness_f32", [out.map { Double($0) }])
    }
    do {
        let fef: [Double] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Double] = try springFixedEnd(e: 200.0, i: 3.0, l: 4.0, k1: 2.0, k2: 3.0, fef: fef)
        try replay.compare("spring_fixed_end", [out.map { Double($0) }])
    }
    do {
        let fef: [Float] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        let out: [Float] = try springFixedEnd(e: 200.0, i: 3.0, l: 4.0, k1: 2.0, k2: 3.0, fef: fef)
        try replay.compare("spring_fixed_end_f32", [out.map { Double($0) }])
    }
    do {
        let out: Int = try checkSlices(n: 3, work: 12, disp: 3, react: 3)
        try replay.compare("check_slices", [[Double(out)]])
    }
    do {
        let out: Int = try checkSlicesF32(n: 3, work: 12, disp: 3, react: 3)
        try replay.compare("check_slices_f32", [[Double(out)]])
    }
}
