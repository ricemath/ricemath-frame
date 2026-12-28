// DO NOT EDIT. tools/gen_kotlin.py writes this file.
// Generated replay. Change the generator, then run it again.
package com.ricemath.frame.kotlin

import com.ricemath.frame.Frame as JFrame
import java.nio.file.Files
import java.nio.file.Path

/** Replay the rows that the Java reference test compares. */
fun replay(path: String) {
    val rows = Files.readAllLines(Path.of(path))
    var row = 0
    fun compare(name: String, vararg parts: Any?) {
        val fields = rows[row].split("\t")
        row += 1
        if (fields[0] != name) {
            val message = name
            throw IllegalStateException(message)
        }
        val got = ArrayList<Double>()
        for (part in parts) {
            flatten(part, got)
        }
        if (got.size != fields.size - 1) {
            val message = "output count " + name
            throw IllegalStateException(message)
        }
        for (index in got.indices) {
            val want = fields[index + 1].toDouble()
            val left = java.lang.Double.doubleToLongBits(got[index])
            val right = java.lang.Double.doubleToLongBits(want)
            if (left != right) {
                val message = name + " got " + got[index] + " expected " + want
                throw IllegalStateException(message)
            }
        }
    }
    run {
        val result = Frame.frameLocalStiffness(e = 200.0, a = 1.0, i = 3.0, l = 4.0)
        compare("frame_local_stiffness", result)
    }
    run {
        val result = Frame.frameLocalStiffness(e = 200.0f, a = 1.0f, i = 3.0f, l = 4.0f)
        compare("frame_local_stiffness_f32", result)
    }
    run {
        val start = doubleArrayOf(0.0, 0.0)
        val end = doubleArrayOf(4.0, 0.0)
        val result = Frame.frameGlobalStiffness(e = 200.0, a = 1.0, i = 3.0, start = start, end = end)
        compare("frame_global_stiffness", result)
    }
    run {
        val start = floatArrayOf(0.0f, 0.0f)
        val end = floatArrayOf(4.0f, 0.0f)
        val result = Frame.frameGlobalStiffness(e = 200.0f, a = 1.0f, i = 3.0f, start = start, end = end)
        compare("frame_global_stiffness_f32", result)
    }
    run {
        val start = doubleArrayOf(0.0, 0.0)
        val end = doubleArrayOf(4.0, 0.0)
        val result = Frame.trussGlobalStiffness(e = 200.0, a = 1.0, start = start, end = end)
        compare("truss_global_stiffness", result)
    }
    run {
        val start = floatArrayOf(0.0f, 0.0f)
        val end = floatArrayOf(4.0f, 0.0f)
        val result = Frame.trussGlobalStiffness(e = 200.0f, a = 1.0f, start = start, end = end)
        compare("truss_global_stiffness_f32", result)
    }
    run {
        val result = Frame.releasedLocalStiffness(e = 200.0, a = 1.0, i = 3.0, l = 4.0, release = 2)
        compare("released_local_stiffness", result)
    }
    run {
        val result = Frame.releasedLocalStiffness(e = 200.0f, a = 1.0f, i = 3.0f, l = 4.0f, release = 2)
        compare("released_local_stiffness_f32", result)
    }
    run {
        val fef = doubleArrayOf(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
        val result = Frame.releasedFixedEnd(l = 4.0, fef = fef, release = 2)
        compare("released_fixed_end", result)
    }
    run {
        val fef = floatArrayOf(1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f)
        val result = Frame.releasedFixedEnd(l = 4.0f, fef = fef, release = 2)
        compare("released_fixed_end_f32", result)
    }
    run {
        val start = doubleArrayOf(0.0, 0.0)
        val end = doubleArrayOf(4.0, 0.0)
        val result = Frame.localLoad(qx = 1.0, qy = 1.0, start = start, end = end)
        compare("local_load", result)
    }
    run {
        val start = floatArrayOf(0.0f, 0.0f)
        val end = floatArrayOf(4.0f, 0.0f)
        val result = Frame.localLoad(qx = 1.0f, qy = 1.0f, start = start, end = end)
        compare("local_load_f32", result)
    }
    run {
        val start = doubleArrayOf(0.0, 0.0)
        val end = doubleArrayOf(4.0, 0.0)
        val result = Frame.projectedLoad(qy = 1.0, start = start, end = end)
        compare("projected_load", result)
    }
    run {
        val start = floatArrayOf(0.0f, 0.0f)
        val end = floatArrayOf(4.0f, 0.0f)
        val result = Frame.projectedLoad(qy = 1.0f, start = start, end = end)
        compare("projected_load_f32", result)
    }
    run {
        val result = Frame.fefUniform(w = -2.0, l = 4.0)
        compare("fef_uniform", result)
    }
    run {
        val result = Frame.fefUniform(w = -2.0f, l = 4.0f)
        compare("fef_uniform_f32", result)
    }
    run {
        val result = Frame.fefPartialUniform(w = -2.0, a = 1.0, b = 3.0, l = 4.0)
        compare("fef_partial_uniform", result)
    }
    run {
        val result = Frame.fefPartialUniform(w = -2.0f, a = 1.0f, b = 3.0f, l = 4.0f)
        compare("fef_partial_uniform_f32", result)
    }
    run {
        val result = Frame.fefPoint(p = 1.0, a = 1.0, l = 4.0)
        compare("fef_point", result)
    }
    run {
        val result = Frame.fefPoint(p = 1.0f, a = 1.0f, l = 4.0f)
        compare("fef_point_f32", result)
    }
    run {
        val result = Frame.fefCouple(m = 1.0, a = 1.0, l = 4.0)
        compare("fef_couple", result)
    }
    run {
        val result = Frame.fefCouple(m = 1.0f, a = 1.0f, l = 4.0f)
        compare("fef_couple_f32", result)
    }
    run {
        val result = Frame.fefLinear(w1 = -2.0, w2 = -3.0, a = 1.0, b = 3.0, l = 4.0)
        compare("fef_linear", result)
    }
    run {
        val result = Frame.fefLinear(w1 = -2.0f, w2 = -3.0f, a = 1.0f, b = 3.0f, l = 4.0f)
        compare("fef_linear_f32", result)
    }
    run {
        val result = Frame.fefAxialUniform(n = 2.0, l = 4.0)
        compare("fef_axial_uniform", result)
    }
    run {
        val result = Frame.fefAxialUniform(n = 2.0f, l = 4.0f)
        compare("fef_axial_uniform_f32", result)
    }
    run {
        val result = Frame.fefAxialPoint(p = 1.0, a = 1.0, l = 4.0)
        compare("fef_axial_point", result)
    }
    run {
        val result = Frame.fefAxialPoint(p = 1.0f, a = 1.0f, l = 4.0f)
        compare("fef_axial_point_f32", result)
    }
    run {
        val result = Frame.fefThermal(e = 200.0, a = 1.0, i = 3.0, alpha = 0.001, dt = 3.0, dtGrad = 2.0, depth = 2.0)
        compare("fef_thermal", result)
    }
    run {
        val result = Frame.fefThermal(e = 200.0f, a = 1.0f, i = 3.0f, alpha = 0.001f, dt = 3.0f, dtGrad = 2.0f, depth = 2.0f)
        compare("fef_thermal_f32", result)
    }
    run {
        val q = doubleArrayOf(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
        val result = Frame.sectionForces(q = q, w = -2.0, n = 2.0, l = 4.0, x = 2.0)
        compare("section_forces", result)
    }
    run {
        val q = floatArrayOf(1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f)
        val result = Frame.sectionForces(q = q, w = -2.0f, n = 2.0f, l = 4.0f, x = 2.0f)
        compare("section_forces_f32", result)
    }
    run {
        val d = doubleArrayOf(0.0, 0.0, 0.0, 0.1, 0.2, 0.3)
        val result = Frame.sectionDeflection(d = d, e = 200.0, i = 3.0, w = -2.0, l = 4.0, x = 2.0)
        compare("section_deflection", result)
    }
    run {
        val d = floatArrayOf(0.0f, 0.0f, 0.0f, 0.1f, 0.2f, 0.3f)
        val result = Frame.sectionDeflection(d = d, e = 200.0f, i = 3.0f, w = -2.0f, l = 4.0f, x = 2.0f)
        compare("section_deflection_f32", result)
    }
    run {
        val q = doubleArrayOf(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
        val result = Frame.sectionForcesPoint(q = q, p = 1.0, a = 1.0, l = 4.0, x = 2.0)
        compare("section_forces_point", result)
    }
    run {
        val q = floatArrayOf(1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f)
        val result = Frame.sectionForcesPoint(q = q, p = 1.0f, a = 1.0f, l = 4.0f, x = 2.0f)
        compare("section_forces_point_f32", result)
    }
    run {
        val q = doubleArrayOf(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
        val result = Frame.sectionForcesLinear(q = q, w1 = -2.0, w2 = -3.0, a = 1.0, b = 3.0, l = 4.0, x = 2.0)
        compare("section_forces_linear", result)
    }
    run {
        val q = floatArrayOf(1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f)
        val result = Frame.sectionForcesLinear(q = q, w1 = -2.0f, w2 = -3.0f, a = 1.0f, b = 3.0f, l = 4.0f, x = 2.0f)
        compare("section_forces_linear_f32", result)
    }
    run {
        val q = doubleArrayOf(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
        val result = Frame.sectionForcesCouple(q = q, m = 1.0, a = 1.0, l = 4.0, x = 2.0)
        compare("section_forces_couple", result)
    }
    run {
        val q = floatArrayOf(1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f)
        val result = Frame.sectionForcesCouple(q = q, m = 1.0f, a = 1.0f, l = 4.0f, x = 2.0f)
        compare("section_forces_couple_f32", result)
    }
    run {
        val d = doubleArrayOf(0.0, 0.0, 0.0, 0.1, 0.2, 0.3)
        val result = Frame.sectionDeflectionPoint(d = d, e = 200.0, i = 3.0, p = 1.0, a = 1.0, l = 4.0, x = 2.0)
        compare("section_deflection_point", result)
    }
    run {
        val d = floatArrayOf(0.0f, 0.0f, 0.0f, 0.1f, 0.2f, 0.3f)
        val result = Frame.sectionDeflectionPoint(d = d, e = 200.0f, i = 3.0f, p = 1.0f, a = 1.0f, l = 4.0f, x = 2.0f)
        compare("section_deflection_point_f32", result)
    }
    run {
        val d = doubleArrayOf(0.0, 0.0, 0.0, 0.1, 0.2, 0.3)
        val result = Frame.sectionDeflectionCouple(d = d, e = 200.0, i = 3.0, m = 1.0, a = 1.0, l = 4.0, x = 2.0)
        compare("section_deflection_couple", result)
    }
    run {
        val d = floatArrayOf(0.0f, 0.0f, 0.0f, 0.1f, 0.2f, 0.3f)
        val result = Frame.sectionDeflectionCouple(d = d, e = 200.0f, i = 3.0f, m = 1.0f, a = 1.0f, l = 4.0f, x = 2.0f)
        compare("section_deflection_couple_f32", result)
    }
    run {
        val d = doubleArrayOf(0.0, 0.0, 0.0, 0.1, 0.2, 0.3)
        val load = doubleArrayOf(-1.0, -2.0, 1.0, 3.0)
        val result = Frame.sectionDeflectionLinear(d = d, e = 200.0, i = 3.0, load = load, l = 4.0, x = 2.0)
        compare("section_deflection_linear", result)
    }
    run {
        val d = floatArrayOf(0.0f, 0.0f, 0.0f, 0.1f, 0.2f, 0.3f)
        val load = floatArrayOf(-1.0f, -2.0f, 1.0f, 3.0f)
        val result = Frame.sectionDeflectionLinear(d = d, e = 200.0f, i = 3.0f, load = load, l = 4.0f, x = 2.0f)
        compare("section_deflection_linear_f32", result)
    }
    run {
        val a = doubleArrayOf(4.0, 1.0, 1.0, 3.0)
        val b = doubleArrayOf(1.0, 2.0)
        Frame.ldltSolve(a = a, aLen = 4L, b = b, n = 2L)
        compare("ldlt_solve", a, b)
    }
    run {
        val a = floatArrayOf(4.0f, 1.0f, 1.0f, 3.0f)
        val b = floatArrayOf(1.0f, 2.0f)
        Frame.ldltSolve(a = a, aLen = 4L, b = b, n = 2L)
        compare("ldlt_solve_f32", a, b)
    }
    run {
        val start = doubleArrayOf(0.0, 0.0, 0.0)
        val end = doubleArrayOf(4.0, 0.0, 0.0)
        val up = doubleArrayOf(0.0, 0.0, 1.0)
        val result = Frame.frame3dRotation(start = start, end = end, up = up)
        compare("frame3d_rotation", result)
    }
    run {
        val result = Frame.frame3dLocalStiffness(e = 200.0, g = 80.0, area = 2.0, iy = 3.0, iz = 4.0, j = 1.0, l = 4.0)
        compare("frame3d_local_stiffness", result)
    }
    run {
        val start = doubleArrayOf(0.0, 0.0, 0.0)
        val end = doubleArrayOf(4.0, 0.0, 0.0)
        val up = doubleArrayOf(0.0, 0.0, 1.0)
        val result = Frame.frame3dGlobalStiffness(e = 200.0, g = 80.0, area = 2.0, iy = 3.0, iz = 4.0, j = 1.0, start = start, end = end, up = up)
        compare("frame3d_global_stiffness", result)
    }
    run {
        val result = Frame.frame3dAmplifyPDeltaAf(firstOrder = 2.0, p = 1.0, pCr = 10.0)
        compare("frame3d_amplify_p_delta_af", doubleArrayOf(result))
    }
    run {
        val cases = doubleArrayOf(1.0, 2.0, 3.0, 4.0)
        val factors = doubleArrayOf(2.0, 3.0)
        val out = doubleArrayOf(0.0, 0.0)
        Frame.frame3dCombine(cases = cases, factors = factors, count = 2L, len = 2L, out = out)
        compare("frame3d_combine", out)
    }
    run {
        val start = floatArrayOf(0.0f, 0.0f, 0.0f)
        val end = floatArrayOf(4.0f, 0.0f, 0.0f)
        val up = floatArrayOf(0.0f, 0.0f, 1.0f)
        val result = Frame.frame3dRotation(start = start, end = end, up = up)
        compare("frame3d_rotation_f32", result)
    }
    run {
        val result = Frame.frame3dLocalStiffness(e = 200.0f, g = 80.0f, area = 2.0f, iy = 3.0f, iz = 4.0f, j = 1.0f, l = 4.0f)
        compare("frame3d_local_stiffness_f32", result)
    }
    run {
        val start = floatArrayOf(0.0f, 0.0f, 0.0f)
        val end = floatArrayOf(4.0f, 0.0f, 0.0f)
        val up = floatArrayOf(0.0f, 0.0f, 1.0f)
        val result = Frame.frame3dGlobalStiffness(e = 200.0f, g = 80.0f, area = 2.0f, iy = 3.0f, iz = 4.0f, j = 1.0f, start = start, end = end, up = up)
        compare("frame3d_global_stiffness_f32", result)
    }
    run {
        val result = Frame.frame3dAmplifyPDeltaAf(firstOrder = 2.0f, p = 1.0f, pCr = 10.0f)
        compare("frame3d_amplify_p_delta_af_f32", floatArrayOf(result))
    }
    run {
        val cases = floatArrayOf(1.0f, 2.0f, 3.0f, 4.0f)
        val factors = floatArrayOf(2.0f, 3.0f)
        val out = floatArrayOf(0.0f, 0.0f)
        Frame.frame3dCombine(cases = cases, factors = factors, count = 2L, len = 2L, out = out)
        compare("frame3d_combine_f32", out)
    }
    run {
        val result = Frame.inclinedRotation(cos = 0.6, sin = 0.8)
        compare("inclined_rotation", result)
    }
    run {
        val k = doubleArrayOf(1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0)
        val f = doubleArrayOf(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
        Frame.inclinedRestrain(k = k, kLen = 36L, f = f, n = 6L, node = 1L, cos = 0.6, sin = 0.8)
        compare("inclined_restrain", k, f)
    }
    run {
        val v = doubleArrayOf(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
        Frame.inclinedRestore(v = v, n = 6L, node = 1L, cos = 0.6, sin = 0.8)
        compare("inclined_restore", v)
    }
    run {
        val a = doubleArrayOf(4.0, 1.0, 1.0, 3.0)
        val result = Frame.halfBandwidth(a = a, aLen = 4L, n = 2L)
        compare("half_bandwidth", longArrayOf(result))
    }
    run {
        val a = doubleArrayOf(4.0, 1.0, 1.0, 3.0)
        val band = doubleArrayOf(4.0, 0.0, 3.0, 1.0)
        Frame.bandFromDense(a = a, aLen = 4L, n = 2L, bw = 1L, band = band, bandLen = 4L)
        compare("band_from_dense", band)
    }
    run {
        val band = doubleArrayOf(4.0, 0.0, 3.0, 1.0)
        val b = doubleArrayOf(1.0, 2.0)
        Frame.bandLdltSolve(band = band, bandLen = 4L, bw = 1L, b = b, n = 2L)
        compare("band_ldlt_solve", band, b)
    }
    run {
        val result = Frame.inclinedRotation(cos = 0.6f, sin = 0.8f)
        compare("inclined_rotation_f32", result)
    }
    run {
        val k = floatArrayOf(1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f)
        val f = floatArrayOf(1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f)
        Frame.inclinedRestrain(k = k, kLen = 36L, f = f, n = 6L, node = 1L, cos = 0.6f, sin = 0.8f)
        compare("inclined_restrain_f32", k, f)
    }
    run {
        val v = floatArrayOf(1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f)
        Frame.inclinedRestore(v = v, n = 6L, node = 1L, cos = 0.6f, sin = 0.8f)
        compare("inclined_restore_f32", v)
    }
    run {
        val a = floatArrayOf(4.0f, 1.0f, 1.0f, 3.0f)
        val result = Frame.halfBandwidth(a = a, aLen = 4L, n = 2L)
        compare("half_bandwidth_f32", longArrayOf(result))
    }
    run {
        val a = floatArrayOf(4.0f, 1.0f, 1.0f, 3.0f)
        val band = floatArrayOf(4.0f, 0.0f, 3.0f, 1.0f)
        Frame.bandFromDense(a = a, aLen = 4L, n = 2L, bw = 1L, band = band, bandLen = 4L)
        compare("band_from_dense_f32", band)
    }
    run {
        val band = floatArrayOf(4.0f, 0.0f, 3.0f, 1.0f)
        val b = floatArrayOf(1.0f, 2.0f)
        Frame.bandLdltSolve(band = band, bandLen = 4L, bw = 1L, b = b, n = 2L)
        compare("band_ldlt_solve_f32", band, b)
    }
    run {
        val result = Frame.workLen(n = 2L)
        compare("work_len", longArrayOf(result))
    }
    run {
        val result = Frame.frameLocalGeometricStiffness(n = 2.0, l = 4.0)
        compare("frame_local_geometric_stiffness", result)
    }
    run {
        val result = Frame.frameLocalGeometricStiffness(n = 2.0f, l = 4.0f)
        compare("frame_local_geometric_stiffness_f32", result)
    }
    run {
        val start = doubleArrayOf(0.0, 0.0)
        val end = doubleArrayOf(4.0, 0.0)
        val result = Frame.frameGlobalGeometricStiffness(n = 2.0, start = start, end = end)
        compare("frame_global_geometric_stiffness", result)
    }
    run {
        val start = floatArrayOf(0.0f, 0.0f)
        val end = floatArrayOf(4.0f, 0.0f)
        val result = Frame.frameGlobalGeometricStiffness(n = 2.0f, start = start, end = end)
        compare("frame_global_geometric_stiffness_f32", result)
    }
    run {
        val result = Frame.timoshenkoLocalStiffness(e = 200.0, g = 80.0, a = 1.0, aShear = 1.0, i = 3.0, l = 4.0)
        compare("timoshenko_local_stiffness", result)
    }
    run {
        val result = Frame.timoshenkoLocalStiffness(e = 200.0f, g = 80.0f, a = 1.0f, aShear = 1.0f, i = 3.0f, l = 4.0f)
        compare("timoshenko_local_stiffness_f32", result)
    }
    run {
        val start = doubleArrayOf(0.0, 0.0)
        val end = doubleArrayOf(4.0, 0.0)
        val result = Frame.timoshenkoGlobalStiffness(e = 200.0, g = 80.0, a = 1.0, aShear = 1.0, i = 3.0, start = start, end = end)
        compare("timoshenko_global_stiffness", result)
    }
    run {
        val start = floatArrayOf(0.0f, 0.0f)
        val end = floatArrayOf(4.0f, 0.0f)
        val result = Frame.timoshenkoGlobalStiffness(e = 200.0f, g = 80.0f, a = 1.0f, aShear = 1.0f, i = 3.0f, start = start, end = end)
        compare("timoshenko_global_stiffness_f32", result)
    }
    run {
        val result = Frame.springLocalStiffness(e = 200.0, a = 1.0, i = 3.0, l = 4.0, k1 = 2.0, k2 = 3.0)
        compare("spring_local_stiffness", result)
    }
    run {
        val result = Frame.springLocalStiffness(e = 200.0f, a = 1.0f, i = 3.0f, l = 4.0f, k1 = 2.0f, k2 = 3.0f)
        compare("spring_local_stiffness_f32", result)
    }
    run {
        val fef = doubleArrayOf(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)
        val result = Frame.springFixedEnd(e = 200.0, i = 3.0, l = 4.0, k1 = 2.0, k2 = 3.0, fef = fef)
        compare("spring_fixed_end", result)
    }
    run {
        val fef = floatArrayOf(1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f)
        val result = Frame.springFixedEnd(e = 200.0f, i = 3.0f, l = 4.0f, k1 = 2.0f, k2 = 3.0f, fef = fef)
        compare("spring_fixed_end_f32", result)
    }
    run {
        val result = Frame.checkSlices(n = 3L, work = 12L, disp = 3L, react = 3L)
        compare("check_slices", longArrayOf(result))
    }
    run {
        val result = Frame.checkSlicesF32(n = 3L, work = 12L, disp = 3L, react = 3L)
        compare("check_slices_f32", longArrayOf(result))
    }
    run {
        val model = JFrame.Truss(doubleArrayOf(0.0, 0.0, 4.0, 0.0), arrayOf(JFrame.Bar(0L, 1L, 200.0, 2.0)), arrayOf(JFrame.Support(0L, intArrayOf(1, 1, 0), DoubleArray(3)), JFrame.Support(1L, intArrayOf(0, 1, 0), DoubleArray(3))), arrayOf(JFrame.NodalLoad(1L, doubleArrayOf(-1.0, -2.0, 0.0))))
        Frame.trussCheck(model = model)
        compare("truss_check")
    }
    run {
        val model = JFrame.FrameModel(doubleArrayOf(0.0, 0.0, 4.0, 0.0), arrayOf(JFrame.Member(0L, 1L, 200.0, 2.0, 3.0, 0)), arrayOf(JFrame.Support(0L, intArrayOf(1, 1, 1), DoubleArray(3))), arrayOf(JFrame.NodalLoad(1L, doubleArrayOf(-1.0, -2.0, 0.0))), arrayOf(JFrame.MemberLoad(0L, doubleArrayOf(0.0, 1.0, 0.0, 0.0, 1.0, 0.0))))
        Frame.frameCheck(model = model)
        compare("frame_check")
    }
    run {
        val model = JFrame.Truss(doubleArrayOf(0.0, 0.0, 4.0, 0.0), arrayOf(JFrame.Bar(0L, 1L, 200.0, 2.0)), arrayOf(JFrame.Support(0L, intArrayOf(1, 1, 0), DoubleArray(3)), JFrame.Support(1L, intArrayOf(0, 1, 0), DoubleArray(3))), arrayOf(JFrame.NodalLoad(1L, doubleArrayOf(-1.0, -2.0, 0.0))))
        val work = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val disp = doubleArrayOf(0.0, 0.0, 0.0, 0.0)
        val react = doubleArrayOf(0.0, 0.0, 0.0, 0.0)
        Frame.trussSolve(model = model, work = work, workLen = 20L, disp = disp, dispLen = 4L, react = react, reactLen = 4L)
        compare("truss_solve", disp, react)
    }
    run {
        val model = JFrame.Truss(doubleArrayOf(0.0, 0.0, 4.0, 0.0), arrayOf(JFrame.Bar(0L, 1L, 200.0, 2.0)), arrayOf(JFrame.Support(0L, intArrayOf(1, 1, 0), DoubleArray(3)), JFrame.Support(1L, intArrayOf(0, 1, 0), DoubleArray(3))), arrayOf(JFrame.NodalLoad(1L, doubleArrayOf(-1.0, -2.0, 0.0))))
        val disp = doubleArrayOf(0.0, 0.0, 0.0, 0.0)
        val out = doubleArrayOf(0.0)
        Frame.barForces(model = model, disp = disp, dispLen = 4L, out = out, outLen = 1L)
        compare("bar_forces", out)
    }
    run {
        val model = JFrame.FrameModel(doubleArrayOf(0.0, 0.0, 4.0, 0.0), arrayOf(JFrame.Member(0L, 1L, 200.0, 2.0, 3.0, 0)), arrayOf(JFrame.Support(0L, intArrayOf(1, 1, 1), DoubleArray(3))), arrayOf(JFrame.NodalLoad(1L, doubleArrayOf(-1.0, -2.0, 0.0))), arrayOf(JFrame.MemberLoad(0L, doubleArrayOf(0.0, 1.0, 0.0, 0.0, 1.0, 0.0))))
        val work = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val disp = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val react = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        Frame.frameSolve(model = model, work = work, workLen = 42L, disp = disp, dispLen = 6L, react = react, reactLen = 6L)
        compare("frame_solve", disp, react)
    }
    run {
        val model = JFrame.FrameModel(doubleArrayOf(0.0, 0.0, 4.0, 0.0), arrayOf(JFrame.Member(0L, 1L, 200.0, 2.0, 3.0, 0)), arrayOf(JFrame.Support(0L, intArrayOf(1, 1, 1), DoubleArray(3))), arrayOf(JFrame.NodalLoad(1L, doubleArrayOf(-1.0, -2.0, 0.0))), arrayOf(JFrame.MemberLoad(0L, doubleArrayOf(0.0, 1.0, 0.0, 0.0, 1.0, 0.0))))
        val disp = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val out = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        Frame.memberEndForces(model = model, disp = disp, dispLen = 6L, out = out, outLen = 1L)
        compare("member_end_forces", out)
    }
    run {
        val model = JFrame.FrameModel(doubleArrayOf(0.0, 0.0, 4.0, 0.0), arrayOf(JFrame.Member(0L, 1L, 200.0, 2.0, 3.0, 0)), arrayOf(JFrame.Support(0L, intArrayOf(1, 1, 1), DoubleArray(3))), arrayOf(JFrame.NodalLoad(1L, doubleArrayOf(-1.0, -2.0, 0.0))), arrayOf(JFrame.MemberLoad(0L, doubleArrayOf(0.0, 1.0, 0.0, 0.0, 1.0, 0.0))))
        val axial = doubleArrayOf(0.0)
        val work = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val disp = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val react = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        Frame.frameSolveWithAxial(model = model, axial = axial, axialLen = 1L, work = work, workLen = 42L, disp = disp, dispLen = 6L, react = react, reactLen = 6L)
        compare("frame_solve_with_axial", disp, react)
    }
    run {
        val model = JFrame.FrameModel(doubleArrayOf(0.0, 0.0, 4.0, 0.0), arrayOf(JFrame.Member(0L, 1L, 200.0, 2.0, 3.0, 0)), arrayOf(JFrame.Support(0L, intArrayOf(1, 1, 1), DoubleArray(3))), arrayOf(JFrame.NodalLoad(1L, doubleArrayOf(-1.0, -2.0, 0.0))), arrayOf(JFrame.MemberLoad(0L, doubleArrayOf(0.0, 1.0, 0.0, 0.0, 1.0, 0.0))))
        val prescribed = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val work = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val disp = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val react = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        Frame.frameSolvePrescribed(model = model, prescribed = prescribed, prescribedLen = 6L, work = work, workLen = 42L, disp = disp, dispLen = 6L, react = react, reactLen = 6L)
        compare("frame_solve_prescribed", disp, react)
    }
    run {
        val model = JFrame.Truss(doubleArrayOf(0.0, 0.0, 4.0, 0.0), arrayOf(JFrame.Bar(0L, 1L, 200.0, 2.0)), arrayOf(JFrame.Support(0L, intArrayOf(1, 1, 0), DoubleArray(3)), JFrame.Support(1L, intArrayOf(0, 1, 0), DoubleArray(3))), arrayOf(JFrame.NodalLoad(1L, doubleArrayOf(-1.0, -2.0, 0.0))))
        val strain = doubleArrayOf(0.01)
        val prescribed = doubleArrayOf(0.0, 0.0, 0.0, 0.0)
        val work = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val disp = doubleArrayOf(0.0, 0.0, 0.0, 0.0)
        val react = doubleArrayOf(0.0, 0.0, 0.0, 0.0)
        Frame.trussSolveImposed(model = model, strain = strain, strainLen = 1L, prescribed = prescribed, prescribedLen = 4L, work = work, workLen = 20L, disp = disp, dispLen = 4L, react = react, reactLen = 4L)
        compare("truss_solve_imposed", disp, react)
    }
    run {
        val model = JFrame.Truss(doubleArrayOf(0.0, 0.0, 4.0, 0.0), arrayOf(JFrame.Bar(0L, 1L, 200.0, 2.0)), arrayOf(JFrame.Support(0L, intArrayOf(1, 1, 0), DoubleArray(3)), JFrame.Support(1L, intArrayOf(0, 1, 0), DoubleArray(3))), arrayOf(JFrame.NodalLoad(1L, doubleArrayOf(-1.0, -2.0, 0.0))))
        val strain = doubleArrayOf(0.01)
        val disp = doubleArrayOf(0.0, 0.0, 0.0, 0.0)
        val out = doubleArrayOf(0.0)
        Frame.barForcesImposed(model = model, strain = strain, strainLen = 1L, disp = disp, dispLen = 4L, out = out, outLen = 1L)
        compare("bar_forces_imposed", out)
    }
    run {
        val model = JFrame.TrussF32(floatArrayOf(0.0f, 0.0f, 4.0f, 0.0f), arrayOf(JFrame.BarF32(0L, 1L, 200.0f, 2.0f)), arrayOf(JFrame.SupportF32(0L, intArrayOf(1, 1, 0), FloatArray(3)), JFrame.SupportF32(1L, intArrayOf(0, 1, 0), FloatArray(3))), arrayOf(JFrame.NodalLoadF32(1L, floatArrayOf(-1.0f, -2.0f, 0.0f))))
        Frame.trussCheck(model = model)
        compare("truss_check_f32")
    }
    run {
        val model = JFrame.FrameF32(floatArrayOf(0.0f, 0.0f, 4.0f, 0.0f), arrayOf(JFrame.MemberF32(0L, 1L, 200.0f, 2.0f, 3.0f, 0)), arrayOf(JFrame.SupportF32(0L, intArrayOf(1, 1, 1), FloatArray(3))), arrayOf(JFrame.NodalLoadF32(1L, floatArrayOf(-1.0f, -2.0f, 0.0f))), arrayOf(JFrame.MemberLoadF32(0L, floatArrayOf(0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f))))
        Frame.frameCheck(model = model)
        compare("frame_check_f32")
    }
    run {
        val model = JFrame.TrussF32(floatArrayOf(0.0f, 0.0f, 4.0f, 0.0f), arrayOf(JFrame.BarF32(0L, 1L, 200.0f, 2.0f)), arrayOf(JFrame.SupportF32(0L, intArrayOf(1, 1, 0), FloatArray(3)), JFrame.SupportF32(1L, intArrayOf(0, 1, 0), FloatArray(3))), arrayOf(JFrame.NodalLoadF32(1L, floatArrayOf(-1.0f, -2.0f, 0.0f))))
        val work = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val disp = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f)
        val react = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f)
        Frame.trussSolve(model = model, work = work, workLen = 20L, disp = disp, dispLen = 4L, react = react, reactLen = 4L)
        compare("truss_solve_f32", disp, react)
    }
    run {
        val model = JFrame.TrussF32(floatArrayOf(0.0f, 0.0f, 4.0f, 0.0f), arrayOf(JFrame.BarF32(0L, 1L, 200.0f, 2.0f)), arrayOf(JFrame.SupportF32(0L, intArrayOf(1, 1, 0), FloatArray(3)), JFrame.SupportF32(1L, intArrayOf(0, 1, 0), FloatArray(3))), arrayOf(JFrame.NodalLoadF32(1L, floatArrayOf(-1.0f, -2.0f, 0.0f))))
        val disp = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f)
        val out = floatArrayOf(0.0f)
        Frame.barForces(model = model, disp = disp, dispLen = 4L, out = out, outLen = 1L)
        compare("bar_forces_f32", out)
    }
    run {
        val model = JFrame.FrameF32(floatArrayOf(0.0f, 0.0f, 4.0f, 0.0f), arrayOf(JFrame.MemberF32(0L, 1L, 200.0f, 2.0f, 3.0f, 0)), arrayOf(JFrame.SupportF32(0L, intArrayOf(1, 1, 1), FloatArray(3))), arrayOf(JFrame.NodalLoadF32(1L, floatArrayOf(-1.0f, -2.0f, 0.0f))), arrayOf(JFrame.MemberLoadF32(0L, floatArrayOf(0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f))))
        val work = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val disp = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val react = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        Frame.frameSolve(model = model, work = work, workLen = 42L, disp = disp, dispLen = 6L, react = react, reactLen = 6L)
        compare("frame_solve_f32", disp, react)
    }
    run {
        val model = JFrame.FrameF32(floatArrayOf(0.0f, 0.0f, 4.0f, 0.0f), arrayOf(JFrame.MemberF32(0L, 1L, 200.0f, 2.0f, 3.0f, 0)), arrayOf(JFrame.SupportF32(0L, intArrayOf(1, 1, 1), FloatArray(3))), arrayOf(JFrame.NodalLoadF32(1L, floatArrayOf(-1.0f, -2.0f, 0.0f))), arrayOf(JFrame.MemberLoadF32(0L, floatArrayOf(0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f))))
        val disp = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val out = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        Frame.memberEndForces(model = model, disp = disp, dispLen = 6L, out = out, outLen = 1L)
        compare("member_end_forces_f32", out)
    }
    run {
        val model = JFrame.FrameF32(floatArrayOf(0.0f, 0.0f, 4.0f, 0.0f), arrayOf(JFrame.MemberF32(0L, 1L, 200.0f, 2.0f, 3.0f, 0)), arrayOf(JFrame.SupportF32(0L, intArrayOf(1, 1, 1), FloatArray(3))), arrayOf(JFrame.NodalLoadF32(1L, floatArrayOf(-1.0f, -2.0f, 0.0f))), arrayOf(JFrame.MemberLoadF32(0L, floatArrayOf(0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f))))
        val axial = floatArrayOf(0.0f)
        val work = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val disp = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val react = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        Frame.frameSolveWithAxial(model = model, axial = axial, axialLen = 1L, work = work, workLen = 42L, disp = disp, dispLen = 6L, react = react, reactLen = 6L)
        compare("frame_solve_with_axial_f32", disp, react)
    }
    run {
        val model = JFrame.FrameF32(floatArrayOf(0.0f, 0.0f, 4.0f, 0.0f), arrayOf(JFrame.MemberF32(0L, 1L, 200.0f, 2.0f, 3.0f, 0)), arrayOf(JFrame.SupportF32(0L, intArrayOf(1, 1, 1), FloatArray(3))), arrayOf(JFrame.NodalLoadF32(1L, floatArrayOf(-1.0f, -2.0f, 0.0f))), arrayOf(JFrame.MemberLoadF32(0L, floatArrayOf(0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f))))
        val prescribed = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val work = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val disp = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val react = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        Frame.frameSolvePrescribed(model = model, prescribed = prescribed, prescribedLen = 6L, work = work, workLen = 42L, disp = disp, dispLen = 6L, react = react, reactLen = 6L)
        compare("frame_solve_prescribed_f32", disp, react)
    }
    run {
        val model = JFrame.TrussF32(floatArrayOf(0.0f, 0.0f, 4.0f, 0.0f), arrayOf(JFrame.BarF32(0L, 1L, 200.0f, 2.0f)), arrayOf(JFrame.SupportF32(0L, intArrayOf(1, 1, 0), FloatArray(3)), JFrame.SupportF32(1L, intArrayOf(0, 1, 0), FloatArray(3))), arrayOf(JFrame.NodalLoadF32(1L, floatArrayOf(-1.0f, -2.0f, 0.0f))))
        val strain = floatArrayOf(0.01f)
        val prescribed = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f)
        val work = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val disp = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f)
        val react = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f)
        Frame.trussSolveImposed(model = model, strain = strain, strainLen = 1L, prescribed = prescribed, prescribedLen = 4L, work = work, workLen = 20L, disp = disp, dispLen = 4L, react = react, reactLen = 4L)
        compare("truss_solve_imposed_f32", disp, react)
    }
    run {
        val model = JFrame.TrussF32(floatArrayOf(0.0f, 0.0f, 4.0f, 0.0f), arrayOf(JFrame.BarF32(0L, 1L, 200.0f, 2.0f)), arrayOf(JFrame.SupportF32(0L, intArrayOf(1, 1, 0), FloatArray(3)), JFrame.SupportF32(1L, intArrayOf(0, 1, 0), FloatArray(3))), arrayOf(JFrame.NodalLoadF32(1L, floatArrayOf(-1.0f, -2.0f, 0.0f))))
        val strain = floatArrayOf(0.01f)
        val disp = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f)
        val out = floatArrayOf(0.0f)
        Frame.barForcesImposed(model = model, strain = strain, strainLen = 1L, disp = disp, dispLen = 4L, out = out, outLen = 1L)
        compare("bar_forces_imposed_f32", out)
    }
    run {
        val model = JFrame.FrameModel(doubleArrayOf(0.0, 0.0, 4.0, 0.0), arrayOf(JFrame.Member(0L, 1L, 200.0, 2.0, 3.0, 0)), arrayOf(JFrame.Support(0L, intArrayOf(1, 1, 1), DoubleArray(3))), arrayOf(JFrame.NodalLoad(1L, doubleArrayOf(-1.0, -2.0, 0.0))), arrayOf(JFrame.MemberLoad(0L, doubleArrayOf(0.0, 1.0, 0.0, 0.0, 1.0, 0.0))))
        val axial = doubleArrayOf(0.0)
        val work = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val disp = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val react = doubleArrayOf(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        val iterations = longArrayOf(0L)
        Frame.frameSolvePDelta(model = model, maxIter = 20L, tol = 0.001, axial = axial, axialLen = 1L, work = work, workLen = 42L, disp = disp, dispLen = 6L, react = react, reactLen = 6L, iterations = iterations)
        compare("frame_solve_p_delta", axial, disp, react, iterations)
    }
    run {
        val model = JFrame.FrameF32(floatArrayOf(0.0f, 0.0f, 4.0f, 0.0f), arrayOf(JFrame.MemberF32(0L, 1L, 200.0f, 2.0f, 3.0f, 0)), arrayOf(JFrame.SupportF32(0L, intArrayOf(1, 1, 1), FloatArray(3))), arrayOf(JFrame.NodalLoadF32(1L, floatArrayOf(-1.0f, -2.0f, 0.0f))), arrayOf(JFrame.MemberLoadF32(0L, floatArrayOf(0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f))))
        val axial = floatArrayOf(0.0f)
        val work = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val disp = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val react = floatArrayOf(0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f)
        val iterations = longArrayOf(0L)
        Frame.frameSolvePDelta(model = model, maxIter = 20L, tol = 0.001f, axial = axial, axialLen = 1L, work = work, workLen = 42L, disp = disp, dispLen = 6L, react = react, reactLen = 6L, iterations = iterations)
        compare("frame_solve_p_delta_f32", axial, disp, react, iterations)
    }
    if (row != rows.size) {
        val message = "reference row count"
        throw IllegalStateException(message)
    }
    println("no replay data: error_kind: the Java reference test does not compare this function")
    println("no replay data: error_kind_name: the Java reference test does not compare this function")
    println("no replay data: version: the Java reference test does not compare this function")
    println("no replay data: frame_local_stiffness_u: the Java reference test does not compare this function")
    println("no replay data: frame_local_stiffness_propagate: the Java reference test does not compare this function")
    println("no replay data: frame_local_geometric_stiffness_u: the Java reference test does not compare this function")
    println("no replay data: frame_local_geometric_stiffness_propagate: the Java reference test does not compare this function")
    println("no replay data: released_local_stiffness_u: the Java reference test does not compare this function")
    println("no replay data: released_local_stiffness_propagate: the Java reference test does not compare this function")
    println("no replay data: timoshenko_local_stiffness_u: the Java reference test does not compare this function")
    println("no replay data: timoshenko_local_stiffness_propagate: the Java reference test does not compare this function")
    println("no replay data: spring_local_stiffness_u: the Java reference test does not compare this function")
    println("no replay data: spring_local_stiffness_propagate: the Java reference test does not compare this function")
    println("no replay data: inclined_rotation_u: the Java reference test does not compare this function")
    println("no replay data: inclined_rotation_propagate: the Java reference test does not compare this function")
    println("no replay data: fef_uniform_u: the Java reference test does not compare this function")
    println("no replay data: fef_uniform_propagate: the Java reference test does not compare this function")
    println("no replay data: fef_partial_uniform_u: the Java reference test does not compare this function")
    println("no replay data: fef_partial_uniform_propagate: the Java reference test does not compare this function")
    println("no replay data: fef_point_u: the Java reference test does not compare this function")
    println("no replay data: fef_point_propagate: the Java reference test does not compare this function")
    println("no replay data: fef_couple_u: the Java reference test does not compare this function")
    println("no replay data: fef_couple_propagate: the Java reference test does not compare this function")
    println("no replay data: fef_linear_u: the Java reference test does not compare this function")
    println("no replay data: fef_linear_propagate: the Java reference test does not compare this function")
    println("no replay data: fef_axial_uniform_u: the Java reference test does not compare this function")
    println("no replay data: fef_axial_uniform_propagate: the Java reference test does not compare this function")
    println("no replay data: fef_axial_point_u: the Java reference test does not compare this function")
    println("no replay data: fef_axial_point_propagate: the Java reference test does not compare this function")
    println("no replay data: fef_thermal_u: the Java reference test does not compare this function")
    println("no replay data: fef_thermal_propagate: the Java reference test does not compare this function")
    println("no replay data: frame3d_local_stiffness_u: the Java reference test does not compare this function")
    println("no replay data: frame3d_local_stiffness_propagate: the Java reference test does not compare this function")
    println("no replay data: frame3d_amplify_p_delta_af_u: the Java reference test does not compare this function")
    println("no replay data: frame3d_amplify_p_delta_af_propagate: the Java reference test does not compare this function")
    println("no replay data: frame_global_stiffness_u: the Java reference test does not compare this function")
    println("no replay data: frame_global_stiffness_propagate: the Java reference test does not compare this function")
    println("no replay data: truss_global_stiffness_u: the Java reference test does not compare this function")
    println("no replay data: truss_global_stiffness_propagate: the Java reference test does not compare this function")
    println("no replay data: frame_global_geometric_stiffness_u: the Java reference test does not compare this function")
    println("no replay data: frame_global_geometric_stiffness_propagate: the Java reference test does not compare this function")
    println("no replay data: frame3d_global_stiffness_u: the Java reference test does not compare this function")
    println("no replay data: frame3d_global_stiffness_propagate: the Java reference test does not compare this function")
    println("no replay data: local_load_u: the Java reference test does not compare this function")
    println("no replay data: local_load_propagate: the Java reference test does not compare this function")
    println("no replay data: projected_load_u: the Java reference test does not compare this function")
    println("no replay data: projected_load_propagate: the Java reference test does not compare this function")
    println("no replay data: timoshenko_global_stiffness_u: the Java reference test does not compare this function")
    println("no replay data: timoshenko_global_stiffness_propagate: the Java reference test does not compare this function")
    println("no replay data: released_fixed_end_u: the Java reference test does not compare this function")
    println("no replay data: released_fixed_end_propagate: the Java reference test does not compare this function")
    println("no replay data: spring_fixed_end_u: the Java reference test does not compare this function")
    println("no replay data: spring_fixed_end_propagate: the Java reference test does not compare this function")
    println("no replay data: section_forces_u: the Java reference test does not compare this function")
    println("no replay data: section_forces_propagate: the Java reference test does not compare this function")
    println("no replay data: section_deflection_u: the Java reference test does not compare this function")
    println("no replay data: section_deflection_propagate: the Java reference test does not compare this function")
    println("no replay data: section_forces_point_u: the Java reference test does not compare this function")
    println("no replay data: section_forces_point_propagate: the Java reference test does not compare this function")
    println("no replay data: section_forces_couple_u: the Java reference test does not compare this function")
    println("no replay data: section_forces_couple_propagate: the Java reference test does not compare this function")
    println("no replay data: section_forces_linear_u: the Java reference test does not compare this function")
    println("no replay data: section_forces_linear_propagate: the Java reference test does not compare this function")
    println("no replay data: section_deflection_point_u: the Java reference test does not compare this function")
    println("no replay data: section_deflection_point_propagate: the Java reference test does not compare this function")
    println("no replay data: section_deflection_couple_u: the Java reference test does not compare this function")
    println("no replay data: section_deflection_couple_propagate: the Java reference test does not compare this function")
    println("no replay data: section_deflection_linear_u: the Java reference test does not compare this function")
    println("no replay data: section_deflection_linear_propagate: the Java reference test does not compare this function")
    println("C reference: " + row + " functions passed")
}

private fun flatten(part: Any?, out: MutableList<Double>) {
    when (part) {
        null -> Unit
        is NamedDoubles -> for (value in part.values) out.add(value)
        is NamedFloats -> for (value in part.values) out.add(value.toDouble())
        is DoubleArray -> for (value in part) out.add(value)
        is FloatArray -> for (value in part) out.add(value.toDouble())
        is LongArray -> for (value in part) out.add(value.toDouble())
        is IntArray -> for (value in part) out.add(value.toDouble())
        is Double -> out.add(part)
        is Float -> out.add(part.toDouble())
        is Long -> out.add(part.toDouble())
        is Int -> out.add(part.toDouble())
        else -> {
            val message = "cannot read " + part.javaClass.name
            throw IllegalStateException(message)
        }
    }
}
