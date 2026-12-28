// DO NOT EDIT. tools/gen_kotlin.py writes this file.
// Generated wrappers. Change the generator, then run it again.
package com.ricemath.frame.kotlin

import com.ricemath.frame.Frame as JFrame
import com.ricemath.frame.FrameException

/**
 * Thin Kotlin calls over the Java frame package.
 * The functions do no calculation and make no native call of their own.
 */
object Frame {
    /**
     * /** Error category decoded from a C error code.
     * Call for `rm_frame_error_kind`.
     * @param code see the Java method
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun errorKind(code: Int): FrameException.Kind {
        return JFrame.errorKind(code)
    }

    /**
     * /** Error category name.
     * Call for `rm_frame_error_kind_name`.
     * @param code see the Java method
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun errorKindName(code: Int): String {
        return JFrame.errorKindName(code)
    }

    /**
     * /** Library version.
     * Call for `rm_frame_version`.
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun version(): String {
        return JFrame.version()
    }

    /**
     * /** frame local stiffness in consistent caller units.
     * Call for `rm_frame_frame_local_stiffness`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param l length
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameLocalStiffness(e: Double, a: Double, i: Double, l: Double): NamedDoubles {
        return namedDoubles(JFrame.frameLocalStiffness(e, a, i, l), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** frame local stiffness f32 in consistent caller units.
     * Call for `rm_frame_frame_local_stiffness_f32`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param l length
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameLocalStiffness(e: Float, a: Float, i: Float, l: Float): NamedFloats {
        return namedFloats(JFrame.frameLocalStiffness(e, a, i, l), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** frame global stiffness in consistent caller units.
     * Call for `rm_frame_frame_global_stiffness`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param start length
     * @param end length
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameGlobalStiffness(e: Double, a: Double, i: Double, start: DoubleArray, end: DoubleArray): NamedDoubles {
        return namedDoubles(JFrame.frameGlobalStiffness(e, a, i, start, end), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** frame global stiffness f32 in consistent caller units.
     * Call for `rm_frame_frame_global_stiffness_f32`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param start length
     * @param end length
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameGlobalStiffness(e: Float, a: Float, i: Float, start: FloatArray, end: FloatArray): NamedFloats {
        return namedFloats(JFrame.frameGlobalStiffness(e, a, i, start, end), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** truss global stiffness in consistent caller units.
     * Call for `rm_frame_truss_global_stiffness`.
     * @param e force per area
     * @param a area
     * @param start length
     * @param end length
     * @return x1_x1, x1_y1, x1_x2, x1_y2, y1_x1, y1_y1, y1_x2, y1_y2, x2_x1, x2_y1, x2_x2, x2_y2, y2_x1, y2_y1, y2_x2, y2_y2
     * @throws FrameException when the Java call rejects the input
     */
    fun trussGlobalStiffness(e: Double, a: Double, start: DoubleArray, end: DoubleArray): NamedDoubles {
        return namedDoubles(JFrame.trussGlobalStiffness(e, a, start, end), listOf("x1_x1", "x1_y1", "x1_x2", "x1_y2", "y1_x1", "y1_y1", "y1_x2", "y1_y2", "x2_x1", "x2_y1", "x2_x2", "x2_y2", "y2_x1", "y2_y1", "y2_x2", "y2_y2"))
    }

    /**
     * /** truss global stiffness f32 in consistent caller units.
     * Call for `rm_frame_truss_global_stiffness_f32`.
     * @param e force per area
     * @param a area
     * @param start length
     * @param end length
     * @return x1_x1, x1_y1, x1_x2, x1_y2, y1_x1, y1_y1, y1_x2, y1_y2, x2_x1, x2_y1, x2_x2, x2_y2, y2_x1, y2_y1, y2_x2, y2_y2
     * @throws FrameException when the Java call rejects the input
     */
    fun trussGlobalStiffness(e: Float, a: Float, start: FloatArray, end: FloatArray): NamedFloats {
        return namedFloats(JFrame.trussGlobalStiffness(e, a, start, end), listOf("x1_x1", "x1_y1", "x1_x2", "x1_y2", "y1_x1", "y1_y1", "y1_x2", "y1_y2", "x2_x1", "x2_y1", "x2_x2", "x2_y2", "y2_x1", "y2_y1", "y2_x2", "y2_y2"))
    }

    /**
     * /** released local stiffness in consistent caller units.
     * Call for `rm_frame_released_local_stiffness`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param l length
     * @param release release code
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun releasedLocalStiffness(e: Double, a: Double, i: Double, l: Double, release: Int = 0): NamedDoubles {
        return namedDoubles(JFrame.releasedLocalStiffness(e, a, i, l, release), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** released local stiffness f32 in consistent caller units.
     * Call for `rm_frame_released_local_stiffness_f32`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param l length
     * @param release release code
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun releasedLocalStiffness(e: Float, a: Float, i: Float, l: Float, release: Int = 0): NamedFloats {
        return namedFloats(JFrame.releasedLocalStiffness(e, a, i, l, release), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** released fixed end in consistent caller units.
     * Call for `rm_frame_released_fixed_end`.
     * @param l length
     * @param fef see the Java method
     * @param release release code
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun releasedFixedEnd(l: Double, fef: DoubleArray, release: Int = 0): NamedDoubles {
        return namedDoubles(JFrame.releasedFixedEnd(l, fef, release), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** released fixed end f32 in consistent caller units.
     * Call for `rm_frame_released_fixed_end_f32`.
     * @param l length
     * @param fef see the Java method
     * @param release release code
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun releasedFixedEnd(l: Float, fef: FloatArray, release: Int = 0): NamedFloats {
        return namedFloats(JFrame.releasedFixedEnd(l, fef, release), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** local load in consistent caller units.
     * Call for `rm_frame_local_load`.
     * @param qx force per length
     * @param qy force per length
     * @param start length
     * @param end length
     * @return along, across
     * @throws FrameException when the Java call rejects the input
     */
    fun localLoad(qx: Double, qy: Double, start: DoubleArray, end: DoubleArray): NamedDoubles {
        return namedDoubles(JFrame.localLoad(qx, qy, start, end), listOf("along", "across"))
    }

    /**
     * /** local load f32 in consistent caller units.
     * Call for `rm_frame_local_load_f32`.
     * @param qx force per length
     * @param qy force per length
     * @param start length
     * @param end length
     * @return along, across
     * @throws FrameException when the Java call rejects the input
     */
    fun localLoad(qx: Float, qy: Float, start: FloatArray, end: FloatArray): NamedFloats {
        return namedFloats(JFrame.localLoad(qx, qy, start, end), listOf("along", "across"))
    }

    /**
     * /** projected load in consistent caller units.
     * Call for `rm_frame_projected_load`.
     * @param qy force per length
     * @param start length
     * @param end length
     * @return along, across
     * @throws FrameException when the Java call rejects the input
     */
    fun projectedLoad(qy: Double, start: DoubleArray, end: DoubleArray): NamedDoubles {
        return namedDoubles(JFrame.projectedLoad(qy, start, end), listOf("along", "across"))
    }

    /**
     * /** projected load f32 in consistent caller units.
     * Call for `rm_frame_projected_load_f32`.
     * @param qy force per length
     * @param start length
     * @param end length
     * @return along, across
     * @throws FrameException when the Java call rejects the input
     */
    fun projectedLoad(qy: Float, start: FloatArray, end: FloatArray): NamedFloats {
        return namedFloats(JFrame.projectedLoad(qy, start, end), listOf("along", "across"))
    }

    /**
     * /** fef uniform in consistent caller units.
     * Call for `rm_frame_fef_uniform`.
     * @param w force per length
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefUniform(w: Double, l: Double): NamedDoubles {
        return namedDoubles(JFrame.fefUniform(w, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef uniform f32 in consistent caller units.
     * Call for `rm_frame_fef_uniform_f32`.
     * @param w force per length
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefUniform(w: Float, l: Float): NamedFloats {
        return namedFloats(JFrame.fefUniform(w, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef partial uniform in consistent caller units.
     * Call for `rm_frame_fef_partial_uniform`.
     * @param w force per length
     * @param a area
     * @param b see the Java method
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefPartialUniform(w: Double, a: Double, b: Double, l: Double): NamedDoubles {
        return namedDoubles(JFrame.fefPartialUniform(w, a, b, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef partial uniform f32 in consistent caller units.
     * Call for `rm_frame_fef_partial_uniform_f32`.
     * @param w force per length
     * @param a area
     * @param b see the Java method
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefPartialUniform(w: Float, a: Float, b: Float, l: Float): NamedFloats {
        return namedFloats(JFrame.fefPartialUniform(w, a, b, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef point in consistent caller units.
     * Call for `rm_frame_fef_point`.
     * @param p force
     * @param a area
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefPoint(p: Double, a: Double, l: Double): NamedDoubles {
        return namedDoubles(JFrame.fefPoint(p, a, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef point f32 in consistent caller units.
     * Call for `rm_frame_fef_point_f32`.
     * @param p force
     * @param a area
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefPoint(p: Float, a: Float, l: Float): NamedFloats {
        return namedFloats(JFrame.fefPoint(p, a, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef couple in consistent caller units.
     * Call for `rm_frame_fef_couple`.
     * @param m force times length
     * @param a area
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefCouple(m: Double, a: Double, l: Double): NamedDoubles {
        return namedDoubles(JFrame.fefCouple(m, a, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef couple f32 in consistent caller units.
     * Call for `rm_frame_fef_couple_f32`.
     * @param m force times length
     * @param a area
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefCouple(m: Float, a: Float, l: Float): NamedFloats {
        return namedFloats(JFrame.fefCouple(m, a, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef linear in consistent caller units.
     * Call for `rm_frame_fef_linear`.
     * @param w1 force per length
     * @param w2 force per length
     * @param a area
     * @param b see the Java method
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefLinear(w1: Double, w2: Double, a: Double, b: Double, l: Double): NamedDoubles {
        return namedDoubles(JFrame.fefLinear(w1, w2, a, b, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef linear f32 in consistent caller units.
     * Call for `rm_frame_fef_linear_f32`.
     * @param w1 force per length
     * @param w2 force per length
     * @param a area
     * @param b see the Java method
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefLinear(w1: Float, w2: Float, a: Float, b: Float, l: Float): NamedFloats {
        return namedFloats(JFrame.fefLinear(w1, w2, a, b, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef axial uniform in consistent caller units.
     * Call for `rm_frame_fef_axial_uniform`.
     * @param n force
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefAxialUniform(n: Double, l: Double): NamedDoubles {
        return namedDoubles(JFrame.fefAxialUniform(n, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef axial uniform f32 in consistent caller units.
     * Call for `rm_frame_fef_axial_uniform_f32`.
     * @param n force
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefAxialUniform(n: Float, l: Float): NamedFloats {
        return namedFloats(JFrame.fefAxialUniform(n, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef axial point in consistent caller units.
     * Call for `rm_frame_fef_axial_point`.
     * @param p force
     * @param a area
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefAxialPoint(p: Double, a: Double, l: Double): NamedDoubles {
        return namedDoubles(JFrame.fefAxialPoint(p, a, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef axial point f32 in consistent caller units.
     * Call for `rm_frame_fef_axial_point_f32`.
     * @param p force
     * @param a area
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefAxialPoint(p: Float, a: Float, l: Float): NamedFloats {
        return namedFloats(JFrame.fefAxialPoint(p, a, l), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef thermal in consistent caller units.
     * Call for `rm_frame_fef_thermal`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param alpha per temperature
     * @param dt temperature
     * @param dtGrad temperature per length
     * @param depth length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefThermal(e: Double, a: Double, i: Double, alpha: Double, dt: Double, dtGrad: Double, depth: Double): NamedDoubles {
        return namedDoubles(JFrame.fefThermal(e, a, i, alpha, dt, dtGrad, depth), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef thermal f32 in consistent caller units.
     * Call for `rm_frame_fef_thermal_f32`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param alpha per temperature
     * @param dt temperature
     * @param dtGrad temperature per length
     * @param depth length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefThermal(e: Float, a: Float, i: Float, alpha: Float, dt: Float, dtGrad: Float, depth: Float): NamedFloats {
        return namedFloats(JFrame.fefThermal(e, a, i, alpha, dt, dtGrad, depth), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** section forces in consistent caller units.
     * Call for `rm_frame_section_forces`.
     * @param q end forces
     * @param w force per length
     * @param n force
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForces(q: DoubleArray, w: Double, n: Double, l: Double, x: Double): NamedDoubles {
        return namedDoubles(JFrame.sectionForces(q, w, n, l, x), listOf("n", "v", "m"))
    }

    /**
     * /** section forces f32 in consistent caller units.
     * Call for `rm_frame_section_forces_f32`.
     * @param q end forces
     * @param w force per length
     * @param n force
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForces(q: FloatArray, w: Float, n: Float, l: Float, x: Float): NamedFloats {
        return namedFloats(JFrame.sectionForces(q, w, n, l, x), listOf("n", "v", "m"))
    }

    /**
     * /** section deflection in consistent caller units.
     * Call for `rm_frame_section_deflection`.
     * @param d end movement
     * @param e force per area
     * @param i length to the fourth power
     * @param w force per length
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflection(d: DoubleArray, e: Double, i: Double, w: Double, l: Double, x: Double): NamedDoubles {
        return namedDoubles(JFrame.sectionDeflection(d, e, i, w, l, x), listOf("u", "v"))
    }

    /**
     * /** section deflection f32 in consistent caller units.
     * Call for `rm_frame_section_deflection_f32`.
     * @param d end movement
     * @param e force per area
     * @param i length to the fourth power
     * @param w force per length
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflection(d: FloatArray, e: Float, i: Float, w: Float, l: Float, x: Float): NamedFloats {
        return namedFloats(JFrame.sectionDeflection(d, e, i, w, l, x), listOf("u", "v"))
    }

    /**
     * /** section forces point in consistent caller units.
     * Call for `rm_frame_section_forces_point`.
     * @param q end forces
     * @param p force
     * @param a area
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesPoint(q: DoubleArray, p: Double, a: Double, l: Double, x: Double): NamedDoubles {
        return namedDoubles(JFrame.sectionForcesPoint(q, p, a, l, x), listOf("n", "v", "m"))
    }

    /**
     * /** section forces point f32 in consistent caller units.
     * Call for `rm_frame_section_forces_point_f32`.
     * @param q end forces
     * @param p force
     * @param a area
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesPoint(q: FloatArray, p: Float, a: Float, l: Float, x: Float): NamedFloats {
        return namedFloats(JFrame.sectionForcesPoint(q, p, a, l, x), listOf("n", "v", "m"))
    }

    /**
     * /** section forces linear in consistent caller units.
     * Call for `rm_frame_section_forces_linear`.
     * @param q end forces
     * @param w1 force per length
     * @param w2 force per length
     * @param a area
     * @param b see the Java method
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesLinear(q: DoubleArray, w1: Double, w2: Double, a: Double, b: Double, l: Double, x: Double): NamedDoubles {
        return namedDoubles(JFrame.sectionForcesLinear(q, w1, w2, a, b, l, x), listOf("n", "v", "m"))
    }

    /**
     * /** section forces linear f32 in consistent caller units.
     * Call for `rm_frame_section_forces_linear_f32`.
     * @param q end forces
     * @param w1 force per length
     * @param w2 force per length
     * @param a area
     * @param b see the Java method
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesLinear(q: FloatArray, w1: Float, w2: Float, a: Float, b: Float, l: Float, x: Float): NamedFloats {
        return namedFloats(JFrame.sectionForcesLinear(q, w1, w2, a, b, l, x), listOf("n", "v", "m"))
    }

    /**
     * /** section forces couple in consistent caller units.
     * Call for `rm_frame_section_forces_couple`.
     * @param q end forces
     * @param m force times length
     * @param a area
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesCouple(q: DoubleArray, m: Double, a: Double, l: Double, x: Double): NamedDoubles {
        return namedDoubles(JFrame.sectionForcesCouple(q, m, a, l, x), listOf("n", "v", "m"))
    }

    /**
     * /** section forces couple f32 in consistent caller units.
     * Call for `rm_frame_section_forces_couple_f32`.
     * @param q end forces
     * @param m force times length
     * @param a area
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesCouple(q: FloatArray, m: Float, a: Float, l: Float, x: Float): NamedFloats {
        return namedFloats(JFrame.sectionForcesCouple(q, m, a, l, x), listOf("n", "v", "m"))
    }

    /**
     * /** section deflection point in consistent caller units.
     * Call for `rm_frame_section_deflection_point`.
     * @param d end movement
     * @param e force per area
     * @param i length to the fourth power
     * @param p force
     * @param a area
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionPoint(d: DoubleArray, e: Double, i: Double, p: Double, a: Double, l: Double, x: Double): NamedDoubles {
        return namedDoubles(JFrame.sectionDeflectionPoint(d, e, i, p, a, l, x), listOf("u", "v"))
    }

    /**
     * /** section deflection point f32 in consistent caller units.
     * Call for `rm_frame_section_deflection_point_f32`.
     * @param d end movement
     * @param e force per area
     * @param i length to the fourth power
     * @param p force
     * @param a area
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionPoint(d: FloatArray, e: Float, i: Float, p: Float, a: Float, l: Float, x: Float): NamedFloats {
        return namedFloats(JFrame.sectionDeflectionPoint(d, e, i, p, a, l, x), listOf("u", "v"))
    }

    /**
     * /** section deflection couple in consistent caller units.
     * Call for `rm_frame_section_deflection_couple`.
     * @param d end movement
     * @param e force per area
     * @param i length to the fourth power
     * @param m force times length
     * @param a area
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionCouple(d: DoubleArray, e: Double, i: Double, m: Double, a: Double, l: Double, x: Double): NamedDoubles {
        return namedDoubles(JFrame.sectionDeflectionCouple(d, e, i, m, a, l, x), listOf("u", "v"))
    }

    /**
     * /** section deflection couple f32 in consistent caller units.
     * Call for `rm_frame_section_deflection_couple_f32`.
     * @param d end movement
     * @param e force per area
     * @param i length to the fourth power
     * @param m force times length
     * @param a area
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionCouple(d: FloatArray, e: Float, i: Float, m: Float, a: Float, l: Float, x: Float): NamedFloats {
        return namedFloats(JFrame.sectionDeflectionCouple(d, e, i, m, a, l, x), listOf("u", "v"))
    }

    /**
     * /** section deflection linear in consistent caller units.
     * Call for `rm_frame_section_deflection_linear`.
     * @param d end movement
     * @param e force per area
     * @param i length to the fourth power
     * @param load see the Java method
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionLinear(d: DoubleArray, e: Double, i: Double, load: DoubleArray, l: Double, x: Double): NamedDoubles {
        return namedDoubles(JFrame.sectionDeflectionLinear(d, e, i, load, l, x), listOf("u", "v"))
    }

    /**
     * /** section deflection linear f32 in consistent caller units.
     * Call for `rm_frame_section_deflection_linear_f32`.
     * @param d end movement
     * @param e force per area
     * @param i length to the fourth power
     * @param load see the Java method
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionLinear(d: FloatArray, e: Float, i: Float, load: FloatArray, l: Float, x: Float): NamedFloats {
        return namedFloats(JFrame.sectionDeflectionLinear(d, e, i, load, l, x), listOf("u", "v"))
    }

    /**
     * /** ldlt solve in consistent caller units.
     * Call for `rm_frame_ldlt_solve`.
     * @param a area
     * @param b see the Java method
     * @param n force
     * @param aLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun ldltSolve(a: DoubleArray, b: DoubleArray, n: Long, aLen: Long = a.size.toLong()): Unit {
        JFrame.ldltSolve(a, aLen, b, n)
    }

    /**
     * /** ldlt solve f32 in consistent caller units.
     * Call for `rm_frame_ldlt_solve_f32`.
     * @param a area
     * @param b see the Java method
     * @param n force
     * @param aLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun ldltSolve(a: FloatArray, b: FloatArray, n: Long, aLen: Long = a.size.toLong()): Unit {
        JFrame.ldltSolve(a, aLen, b, n)
    }

    /**
     * /** frame3d rotation in consistent caller units.
     * Call for `rm_frame_frame3d_rotation`.
     * @param start length
     * @param end length
     * @param up length
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dRotation(start: DoubleArray, end: DoubleArray, up: DoubleArray): NamedDoubles {
        return namedDoubles(JFrame.frame3dRotation(start, end, up), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8"))
    }

    /**
     * /** frame3d local stiffness in consistent caller units.
     * Call for `rm_frame_frame3d_local_stiffness`.
     * @param e force per area
     * @param g force per area
     * @param area area
     * @param iy length to the fourth power
     * @param iz length to the fourth power
     * @param j length to the fourth power
     * @param l length
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dLocalStiffness(e: Double, g: Double, area: Double, iy: Double, iz: Double, j: Double, l: Double): NamedDoubles {
        return namedDoubles(JFrame.frame3dLocalStiffness(e, g, area, iy, iz, j, l), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9", "v10", "v11", "v12", "v13", "v14", "v15", "v16", "v17", "v18", "v19", "v20", "v21", "v22", "v23", "v24", "v25", "v26", "v27", "v28", "v29", "v30", "v31", "v32", "v33", "v34", "v35", "v36", "v37", "v38", "v39", "v40", "v41", "v42", "v43", "v44", "v45", "v46", "v47", "v48", "v49", "v50", "v51", "v52", "v53", "v54", "v55", "v56", "v57", "v58", "v59", "v60", "v61", "v62", "v63", "v64", "v65", "v66", "v67", "v68", "v69", "v70", "v71", "v72", "v73", "v74", "v75", "v76", "v77", "v78", "v79", "v80", "v81", "v82", "v83", "v84", "v85", "v86", "v87", "v88", "v89", "v90", "v91", "v92", "v93", "v94", "v95", "v96", "v97", "v98", "v99", "v100", "v101", "v102", "v103", "v104", "v105", "v106", "v107", "v108", "v109", "v110", "v111", "v112", "v113", "v114", "v115", "v116", "v117", "v118", "v119", "v120", "v121", "v122", "v123", "v124", "v125", "v126", "v127", "v128", "v129", "v130", "v131", "v132", "v133", "v134", "v135", "v136", "v137", "v138", "v139", "v140", "v141", "v142", "v143"))
    }

    /**
     * /** frame3d global stiffness in consistent caller units.
     * Call for `rm_frame_frame3d_global_stiffness`.
     * @param e force per area
     * @param g force per area
     * @param area area
     * @param iy length to the fourth power
     * @param iz length to the fourth power
     * @param j length to the fourth power
     * @param start length
     * @param end length
     * @param up length
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dGlobalStiffness(e: Double, g: Double, area: Double, iy: Double, iz: Double, j: Double, start: DoubleArray, end: DoubleArray, up: DoubleArray): NamedDoubles {
        return namedDoubles(JFrame.frame3dGlobalStiffness(e, g, area, iy, iz, j, start, end, up), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9", "v10", "v11", "v12", "v13", "v14", "v15", "v16", "v17", "v18", "v19", "v20", "v21", "v22", "v23", "v24", "v25", "v26", "v27", "v28", "v29", "v30", "v31", "v32", "v33", "v34", "v35", "v36", "v37", "v38", "v39", "v40", "v41", "v42", "v43", "v44", "v45", "v46", "v47", "v48", "v49", "v50", "v51", "v52", "v53", "v54", "v55", "v56", "v57", "v58", "v59", "v60", "v61", "v62", "v63", "v64", "v65", "v66", "v67", "v68", "v69", "v70", "v71", "v72", "v73", "v74", "v75", "v76", "v77", "v78", "v79", "v80", "v81", "v82", "v83", "v84", "v85", "v86", "v87", "v88", "v89", "v90", "v91", "v92", "v93", "v94", "v95", "v96", "v97", "v98", "v99", "v100", "v101", "v102", "v103", "v104", "v105", "v106", "v107", "v108", "v109", "v110", "v111", "v112", "v113", "v114", "v115", "v116", "v117", "v118", "v119", "v120", "v121", "v122", "v123", "v124", "v125", "v126", "v127", "v128", "v129", "v130", "v131", "v132", "v133", "v134", "v135", "v136", "v137", "v138", "v139", "v140", "v141", "v142", "v143"))
    }

    /**
     * /** frame3d amplify p delta af in consistent caller units.
     * Call for `rm_frame_frame3d_amplify_p_delta_af`.
     * @param firstOrder see the Java method
     * @param p force
     * @param pCr see the Java method
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dAmplifyPDeltaAf(firstOrder: Double, p: Double, pCr: Double): Double {
        return JFrame.frame3dAmplifyPDeltaAf(firstOrder, p, pCr)
    }

    /**
     * /** frame3d combine in consistent caller units.
     * Call for `rm_frame_frame3d_combine`.
     * @param cases see the Java method
     * @param factors see the Java method
     * @param count see the Java method
     * @param len see the Java method
     * @param out see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dCombine(cases: DoubleArray, factors: DoubleArray, count: Long, len: Long, out: DoubleArray): Unit {
        JFrame.frame3dCombine(cases, factors, count, len, out)
    }

    /**
     * /** frame3d rotation f32 in consistent caller units.
     * Call for `rm_frame_frame3d_rotation_f32`.
     * @param start length
     * @param end length
     * @param up length
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dRotation(start: FloatArray, end: FloatArray, up: FloatArray): NamedFloats {
        return namedFloats(JFrame.frame3dRotation(start, end, up), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8"))
    }

    /**
     * /** frame3d local stiffness f32 in consistent caller units.
     * Call for `rm_frame_frame3d_local_stiffness_f32`.
     * @param e force per area
     * @param g force per area
     * @param area area
     * @param iy length to the fourth power
     * @param iz length to the fourth power
     * @param j length to the fourth power
     * @param l length
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dLocalStiffness(e: Float, g: Float, area: Float, iy: Float, iz: Float, j: Float, l: Float): NamedFloats {
        return namedFloats(JFrame.frame3dLocalStiffness(e, g, area, iy, iz, j, l), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9", "v10", "v11", "v12", "v13", "v14", "v15", "v16", "v17", "v18", "v19", "v20", "v21", "v22", "v23", "v24", "v25", "v26", "v27", "v28", "v29", "v30", "v31", "v32", "v33", "v34", "v35", "v36", "v37", "v38", "v39", "v40", "v41", "v42", "v43", "v44", "v45", "v46", "v47", "v48", "v49", "v50", "v51", "v52", "v53", "v54", "v55", "v56", "v57", "v58", "v59", "v60", "v61", "v62", "v63", "v64", "v65", "v66", "v67", "v68", "v69", "v70", "v71", "v72", "v73", "v74", "v75", "v76", "v77", "v78", "v79", "v80", "v81", "v82", "v83", "v84", "v85", "v86", "v87", "v88", "v89", "v90", "v91", "v92", "v93", "v94", "v95", "v96", "v97", "v98", "v99", "v100", "v101", "v102", "v103", "v104", "v105", "v106", "v107", "v108", "v109", "v110", "v111", "v112", "v113", "v114", "v115", "v116", "v117", "v118", "v119", "v120", "v121", "v122", "v123", "v124", "v125", "v126", "v127", "v128", "v129", "v130", "v131", "v132", "v133", "v134", "v135", "v136", "v137", "v138", "v139", "v140", "v141", "v142", "v143"))
    }

    /**
     * /** frame3d global stiffness f32 in consistent caller units.
     * Call for `rm_frame_frame3d_global_stiffness_f32`.
     * @param e force per area
     * @param g force per area
     * @param area area
     * @param iy length to the fourth power
     * @param iz length to the fourth power
     * @param j length to the fourth power
     * @param start length
     * @param end length
     * @param up length
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dGlobalStiffness(e: Float, g: Float, area: Float, iy: Float, iz: Float, j: Float, start: FloatArray, end: FloatArray, up: FloatArray): NamedFloats {
        return namedFloats(JFrame.frame3dGlobalStiffness(e, g, area, iy, iz, j, start, end, up), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9", "v10", "v11", "v12", "v13", "v14", "v15", "v16", "v17", "v18", "v19", "v20", "v21", "v22", "v23", "v24", "v25", "v26", "v27", "v28", "v29", "v30", "v31", "v32", "v33", "v34", "v35", "v36", "v37", "v38", "v39", "v40", "v41", "v42", "v43", "v44", "v45", "v46", "v47", "v48", "v49", "v50", "v51", "v52", "v53", "v54", "v55", "v56", "v57", "v58", "v59", "v60", "v61", "v62", "v63", "v64", "v65", "v66", "v67", "v68", "v69", "v70", "v71", "v72", "v73", "v74", "v75", "v76", "v77", "v78", "v79", "v80", "v81", "v82", "v83", "v84", "v85", "v86", "v87", "v88", "v89", "v90", "v91", "v92", "v93", "v94", "v95", "v96", "v97", "v98", "v99", "v100", "v101", "v102", "v103", "v104", "v105", "v106", "v107", "v108", "v109", "v110", "v111", "v112", "v113", "v114", "v115", "v116", "v117", "v118", "v119", "v120", "v121", "v122", "v123", "v124", "v125", "v126", "v127", "v128", "v129", "v130", "v131", "v132", "v133", "v134", "v135", "v136", "v137", "v138", "v139", "v140", "v141", "v142", "v143"))
    }

    /**
     * /** frame3d amplify p delta af f32 in consistent caller units.
     * Call for `rm_frame_frame3d_amplify_p_delta_af_f32`.
     * @param firstOrder see the Java method
     * @param p force
     * @param pCr see the Java method
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dAmplifyPDeltaAf(firstOrder: Float, p: Float, pCr: Float): Float {
        return JFrame.frame3dAmplifyPDeltaAf(firstOrder, p, pCr)
    }

    /**
     * /** frame3d combine f32 in consistent caller units.
     * Call for `rm_frame_frame3d_combine_f32`.
     * @param cases see the Java method
     * @param factors see the Java method
     * @param count see the Java method
     * @param len see the Java method
     * @param out see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dCombine(cases: FloatArray, factors: FloatArray, count: Long, len: Long, out: FloatArray): Unit {
        JFrame.frame3dCombine(cases, factors, count, len, out)
    }

    /**
     * /** inclined rotation in consistent caller units.
     * Call for `rm_frame_inclined_rotation`.
     * @param cos number
     * @param sin number
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8
     * @throws FrameException when the Java call rejects the input
     */
    fun inclinedRotation(cos: Double, sin: Double): NamedDoubles {
        return namedDoubles(JFrame.inclinedRotation(cos, sin), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8"))
    }

    /**
     * /** inclined restrain in consistent caller units.
     * Call for `rm_frame_inclined_restrain`.
     * @param k see the Java method
     * @param f see the Java method
     * @param n force
     * @param node see the Java method
     * @param cos number
     * @param sin number
     * @param kLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun inclinedRestrain(k: DoubleArray, f: DoubleArray, n: Long, node: Long, cos: Double, sin: Double, kLen: Long = k.size.toLong()): Unit {
        JFrame.inclinedRestrain(k, kLen, f, n, node, cos, sin)
    }

    /**
     * /** inclined restore in consistent caller units.
     * Call for `rm_frame_inclined_restore`.
     * @param v see the Java method
     * @param n force
     * @param node see the Java method
     * @param cos number
     * @param sin number
     * @throws FrameException when the Java call rejects the input
     */
    fun inclinedRestore(v: DoubleArray, n: Long, node: Long, cos: Double, sin: Double): Unit {
        JFrame.inclinedRestore(v, n, node, cos, sin)
    }

    /**
     * /** half bandwidth in consistent caller units.
     * Call for `rm_frame_half_bandwidth`.
     * @param a area
     * @param n force
     * @param aLen see the Java method
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun halfBandwidth(a: DoubleArray, n: Long, aLen: Long = a.size.toLong()): Long {
        return JFrame.halfBandwidth(a, aLen, n)
    }

    /**
     * /** band from dense in consistent caller units.
     * Call for `rm_frame_band_from_dense`.
     * @param a area
     * @param n force
     * @param bw see the Java method
     * @param band see the Java method
     * @param aLen see the Java method
     * @param bandLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun bandFromDense(a: DoubleArray, n: Long, bw: Long, band: DoubleArray, aLen: Long = a.size.toLong(), bandLen: Long = band.size.toLong()): Unit {
        JFrame.bandFromDense(a, aLen, n, bw, band, bandLen)
    }

    /**
     * /** band ldlt solve in consistent caller units.
     * Call for `rm_frame_band_ldlt_solve`.
     * @param band see the Java method
     * @param bw see the Java method
     * @param b see the Java method
     * @param n force
     * @param bandLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun bandLdltSolve(band: DoubleArray, bw: Long, b: DoubleArray, n: Long, bandLen: Long = band.size.toLong()): Unit {
        JFrame.bandLdltSolve(band, bandLen, bw, b, n)
    }

    /**
     * /** inclined rotation f32 in consistent caller units.
     * Call for `rm_frame_inclined_rotation_f32`.
     * @param cos number
     * @param sin number
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8
     * @throws FrameException when the Java call rejects the input
     */
    fun inclinedRotation(cos: Float, sin: Float): NamedFloats {
        return namedFloats(JFrame.inclinedRotation(cos, sin), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8"))
    }

    /**
     * /** inclined restrain f32 in consistent caller units.
     * Call for `rm_frame_inclined_restrain_f32`.
     * @param k see the Java method
     * @param f see the Java method
     * @param n force
     * @param node see the Java method
     * @param cos number
     * @param sin number
     * @param kLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun inclinedRestrain(k: FloatArray, f: FloatArray, n: Long, node: Long, cos: Float, sin: Float, kLen: Long = k.size.toLong()): Unit {
        JFrame.inclinedRestrain(k, kLen, f, n, node, cos, sin)
    }

    /**
     * /** inclined restore f32 in consistent caller units.
     * Call for `rm_frame_inclined_restore_f32`.
     * @param v see the Java method
     * @param n force
     * @param node see the Java method
     * @param cos number
     * @param sin number
     * @throws FrameException when the Java call rejects the input
     */
    fun inclinedRestore(v: FloatArray, n: Long, node: Long, cos: Float, sin: Float): Unit {
        JFrame.inclinedRestore(v, n, node, cos, sin)
    }

    /**
     * /** half bandwidth f32 in consistent caller units.
     * Call for `rm_frame_half_bandwidth_f32`.
     * @param a area
     * @param n force
     * @param aLen see the Java method
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun halfBandwidth(a: FloatArray, n: Long, aLen: Long = a.size.toLong()): Long {
        return JFrame.halfBandwidth(a, aLen, n)
    }

    /**
     * /** band from dense f32 in consistent caller units.
     * Call for `rm_frame_band_from_dense_f32`.
     * @param a area
     * @param n force
     * @param bw see the Java method
     * @param band see the Java method
     * @param aLen see the Java method
     * @param bandLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun bandFromDense(a: FloatArray, n: Long, bw: Long, band: FloatArray, aLen: Long = a.size.toLong(), bandLen: Long = band.size.toLong()): Unit {
        JFrame.bandFromDense(a, aLen, n, bw, band, bandLen)
    }

    /**
     * /** band ldlt solve f32 in consistent caller units.
     * Call for `rm_frame_band_ldlt_solve_f32`.
     * @param band see the Java method
     * @param bw see the Java method
     * @param b see the Java method
     * @param n force
     * @param bandLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun bandLdltSolve(band: FloatArray, bw: Long, b: FloatArray, n: Long, bandLen: Long = band.size.toLong()): Unit {
        JFrame.bandLdltSolve(band, bandLen, bw, b, n)
    }

    /**
     * /** work len in consistent caller units.
     * Call for `rm_frame_work_len`.
     * @param n force
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun workLen(n: Long): Long {
        return JFrame.workLen(n)
    }

    /**
     * /** frame local geometric stiffness in consistent caller units.
     * Call for `rm_frame_frame_local_geometric_stiffness`.
     * @param n force
     * @param l length
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameLocalGeometricStiffness(n: Double, l: Double): NamedDoubles {
        return namedDoubles(JFrame.frameLocalGeometricStiffness(n, l), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** frame local geometric stiffness f32 in consistent caller units.
     * Call for `rm_frame_frame_local_geometric_stiffness_f32`.
     * @param n force
     * @param l length
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameLocalGeometricStiffness(n: Float, l: Float): NamedFloats {
        return namedFloats(JFrame.frameLocalGeometricStiffness(n, l), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** frame global geometric stiffness in consistent caller units.
     * Call for `rm_frame_frame_global_geometric_stiffness`.
     * @param n force
     * @param start length
     * @param end length
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameGlobalGeometricStiffness(n: Double, start: DoubleArray, end: DoubleArray): NamedDoubles {
        return namedDoubles(JFrame.frameGlobalGeometricStiffness(n, start, end), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** frame global geometric stiffness f32 in consistent caller units.
     * Call for `rm_frame_frame_global_geometric_stiffness_f32`.
     * @param n force
     * @param start length
     * @param end length
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameGlobalGeometricStiffness(n: Float, start: FloatArray, end: FloatArray): NamedFloats {
        return namedFloats(JFrame.frameGlobalGeometricStiffness(n, start, end), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** timoshenko local stiffness in consistent caller units.
     * Call for `rm_frame_timoshenko_local_stiffness`.
     * @param e force per area
     * @param g force per area
     * @param a area
     * @param aShear area
     * @param i length to the fourth power
     * @param l length
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun timoshenkoLocalStiffness(e: Double, g: Double, a: Double, aShear: Double, i: Double, l: Double): NamedDoubles {
        return namedDoubles(JFrame.timoshenkoLocalStiffness(e, g, a, aShear, i, l), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** timoshenko local stiffness f32 in consistent caller units.
     * Call for `rm_frame_timoshenko_local_stiffness_f32`.
     * @param e force per area
     * @param g force per area
     * @param a area
     * @param aShear area
     * @param i length to the fourth power
     * @param l length
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun timoshenkoLocalStiffness(e: Float, g: Float, a: Float, aShear: Float, i: Float, l: Float): NamedFloats {
        return namedFloats(JFrame.timoshenkoLocalStiffness(e, g, a, aShear, i, l), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** timoshenko global stiffness in consistent caller units.
     * Call for `rm_frame_timoshenko_global_stiffness`.
     * @param e force per area
     * @param g force per area
     * @param a area
     * @param aShear area
     * @param i length to the fourth power
     * @param start length
     * @param end length
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun timoshenkoGlobalStiffness(e: Double, g: Double, a: Double, aShear: Double, i: Double, start: DoubleArray, end: DoubleArray): NamedDoubles {
        return namedDoubles(JFrame.timoshenkoGlobalStiffness(e, g, a, aShear, i, start, end), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** timoshenko global stiffness f32 in consistent caller units.
     * Call for `rm_frame_timoshenko_global_stiffness_f32`.
     * @param e force per area
     * @param g force per area
     * @param a area
     * @param aShear area
     * @param i length to the fourth power
     * @param start length
     * @param end length
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun timoshenkoGlobalStiffness(e: Float, g: Float, a: Float, aShear: Float, i: Float, start: FloatArray, end: FloatArray): NamedFloats {
        return namedFloats(JFrame.timoshenkoGlobalStiffness(e, g, a, aShear, i, start, end), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** spring local stiffness in consistent caller units.
     * Call for `rm_frame_spring_local_stiffness`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param l length
     * @param k1 moment per radian
     * @param k2 moment per radian
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun springLocalStiffness(e: Double, a: Double, i: Double, l: Double, k1: Double, k2: Double): NamedDoubles {
        return namedDoubles(JFrame.springLocalStiffness(e, a, i, l, k1, k2), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** spring local stiffness f32 in consistent caller units.
     * Call for `rm_frame_spring_local_stiffness_f32`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param l length
     * @param k1 moment per radian
     * @param k2 moment per radian
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun springLocalStiffness(e: Float, a: Float, i: Float, l: Float, k1: Float, k2: Float): NamedFloats {
        return namedFloats(JFrame.springLocalStiffness(e, a, i, l, k1, k2), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** spring fixed end in consistent caller units.
     * Call for `rm_frame_spring_fixed_end`.
     * @param e force per area
     * @param i length to the fourth power
     * @param l length
     * @param k1 moment per radian
     * @param k2 moment per radian
     * @param fef see the Java method
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun springFixedEnd(e: Double, i: Double, l: Double, k1: Double, k2: Double, fef: DoubleArray): NamedDoubles {
        return namedDoubles(JFrame.springFixedEnd(e, i, l, k1, k2, fef), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** spring fixed end f32 in consistent caller units.
     * Call for `rm_frame_spring_fixed_end_f32`.
     * @param e force per area
     * @param i length to the fourth power
     * @param l length
     * @param k1 moment per radian
     * @param k2 moment per radian
     * @param fef see the Java method
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun springFixedEnd(e: Float, i: Float, l: Float, k1: Float, k2: Float, fef: FloatArray): NamedFloats {
        return namedFloats(JFrame.springFixedEnd(e, i, l, k1, k2, fef), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** check slices in consistent caller units.
     * Call for `rm_frame_check_slices`.
     * @param n force
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun checkSlices(n: Long, work: Long, disp: Long, react: Long): Long {
        return JFrame.checkSlices(n, work, disp, react)
    }

    /**
     * /** check slices f32 in consistent caller units.
     * Call for `rm_frame_check_slices_f32`.
     * @param n force
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun checkSlicesF32(n: Long, work: Long, disp: Long, react: Long): Long {
        return JFrame.checkSlicesF32(n, work, disp, react)
    }

    /**
     * /** truss check in consistent caller units.
     * Call for `rm_frame_truss_check`.
     * @param model see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun trussCheck(model: JFrame.Truss): Unit {
        JFrame.trussCheck(model)
    }

    /**
     * /** frame check in consistent caller units.
     * Call for `rm_frame_frame_check`.
     * @param model see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frameCheck(model: JFrame.FrameModel): Unit {
        JFrame.frameCheck(model)
    }

    /**
     * /** truss solve in consistent caller units.
     * Call for `rm_frame_truss_solve`.
     * @param model see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun trussSolve(model: JFrame.Truss, work: DoubleArray, disp: DoubleArray, react: DoubleArray, workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.trussSolve(model, work, workLen, disp, dispLen, react, reactLen)
    }

    /**
     * /** bar forces in consistent caller units.
     * Call for `rm_frame_bar_forces`.
     * @param model see the Java method
     * @param disp see the Java method
     * @param out see the Java method
     * @param dispLen see the Java method
     * @param outLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun barForces(model: JFrame.Truss, disp: DoubleArray, out: DoubleArray, dispLen: Long = disp.size.toLong(), outLen: Long = out.size.toLong()): Unit {
        JFrame.barForces(model, disp, dispLen, out, outLen)
    }

    /**
     * /** frame solve in consistent caller units.
     * Call for `rm_frame_frame_solve`.
     * @param model see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frameSolve(model: JFrame.FrameModel, work: DoubleArray, disp: DoubleArray, react: DoubleArray, workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.frameSolve(model, work, workLen, disp, dispLen, react, reactLen)
    }

    /**
     * /** member end forces in consistent caller units.
     * Call for `rm_frame_member_end_forces`.
     * @param model see the Java method
     * @param disp see the Java method
     * @param out see the Java method
     * @param dispLen see the Java method
     * @param outLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun memberEndForces(model: JFrame.FrameModel, disp: DoubleArray, out: DoubleArray, dispLen: Long = disp.size.toLong(), outLen: Long = out.size.toLong()): Unit {
        JFrame.memberEndForces(model, disp, dispLen, out, outLen)
    }

    /**
     * /** frame solve with axial in consistent caller units.
     * Call for `rm_frame_frame_solve_with_axial`.
     * @param model see the Java method
     * @param axial see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param axialLen see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frameSolveWithAxial(model: JFrame.FrameModel, axial: DoubleArray, work: DoubleArray, disp: DoubleArray, react: DoubleArray, axialLen: Long = axial.size.toLong(), workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.frameSolveWithAxial(model, axial, axialLen, work, workLen, disp, dispLen, react, reactLen)
    }

    /**
     * /** frame solve prescribed in consistent caller units.
     * Call for `rm_frame_frame_solve_prescribed`.
     * @param model see the Java method
     * @param prescribed see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param prescribedLen see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frameSolvePrescribed(model: JFrame.FrameModel, prescribed: DoubleArray, work: DoubleArray, disp: DoubleArray, react: DoubleArray, prescribedLen: Long = prescribed.size.toLong(), workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.frameSolvePrescribed(model, prescribed, prescribedLen, work, workLen, disp, dispLen, react, reactLen)
    }

    /**
     * /** truss solve imposed in consistent caller units.
     * Call for `rm_frame_truss_solve_imposed`.
     * @param model see the Java method
     * @param strain see the Java method
     * @param prescribed see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param strainLen see the Java method
     * @param prescribedLen see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun trussSolveImposed(model: JFrame.Truss, strain: DoubleArray, prescribed: DoubleArray, work: DoubleArray, disp: DoubleArray, react: DoubleArray, strainLen: Long = strain.size.toLong(), prescribedLen: Long = prescribed.size.toLong(), workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.trussSolveImposed(model, strain, strainLen, prescribed, prescribedLen, work, workLen, disp, dispLen, react, reactLen)
    }

    /**
     * /** bar forces imposed in consistent caller units.
     * Call for `rm_frame_bar_forces_imposed`.
     * @param model see the Java method
     * @param strain see the Java method
     * @param disp see the Java method
     * @param out see the Java method
     * @param strainLen see the Java method
     * @param dispLen see the Java method
     * @param outLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun barForcesImposed(model: JFrame.Truss, strain: DoubleArray, disp: DoubleArray, out: DoubleArray, strainLen: Long = strain.size.toLong(), dispLen: Long = disp.size.toLong(), outLen: Long = out.size.toLong()): Unit {
        JFrame.barForcesImposed(model, strain, strainLen, disp, dispLen, out, outLen)
    }

    /**
     * /** truss check f32 in consistent caller units.
     * Call for `rm_frame_truss_check_f32`.
     * @param model see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun trussCheck(model: JFrame.TrussF32): Unit {
        JFrame.trussCheck(model)
    }

    /**
     * /** frame check f32 in consistent caller units.
     * Call for `rm_frame_frame_check_f32`.
     * @param model see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frameCheck(model: JFrame.FrameF32): Unit {
        JFrame.frameCheck(model)
    }

    /**
     * /** truss solve f32 in consistent caller units.
     * Call for `rm_frame_truss_solve_f32`.
     * @param model see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun trussSolve(model: JFrame.TrussF32, work: FloatArray, disp: FloatArray, react: FloatArray, workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.trussSolve(model, work, workLen, disp, dispLen, react, reactLen)
    }

    /**
     * /** bar forces f32 in consistent caller units.
     * Call for `rm_frame_bar_forces_f32`.
     * @param model see the Java method
     * @param disp see the Java method
     * @param out see the Java method
     * @param dispLen see the Java method
     * @param outLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun barForces(model: JFrame.TrussF32, disp: FloatArray, out: FloatArray, dispLen: Long = disp.size.toLong(), outLen: Long = out.size.toLong()): Unit {
        JFrame.barForces(model, disp, dispLen, out, outLen)
    }

    /**
     * /** frame solve f32 in consistent caller units.
     * Call for `rm_frame_frame_solve_f32`.
     * @param model see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frameSolve(model: JFrame.FrameF32, work: FloatArray, disp: FloatArray, react: FloatArray, workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.frameSolve(model, work, workLen, disp, dispLen, react, reactLen)
    }

    /**
     * /** member end forces f32 in consistent caller units.
     * Call for `rm_frame_member_end_forces_f32`.
     * @param model see the Java method
     * @param disp see the Java method
     * @param out see the Java method
     * @param dispLen see the Java method
     * @param outLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun memberEndForces(model: JFrame.FrameF32, disp: FloatArray, out: FloatArray, dispLen: Long = disp.size.toLong(), outLen: Long = out.size.toLong()): Unit {
        JFrame.memberEndForces(model, disp, dispLen, out, outLen)
    }

    /**
     * /** frame solve with axial f32 in consistent caller units.
     * Call for `rm_frame_frame_solve_with_axial_f32`.
     * @param model see the Java method
     * @param axial see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param axialLen see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frameSolveWithAxial(model: JFrame.FrameF32, axial: FloatArray, work: FloatArray, disp: FloatArray, react: FloatArray, axialLen: Long = axial.size.toLong(), workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.frameSolveWithAxial(model, axial, axialLen, work, workLen, disp, dispLen, react, reactLen)
    }

    /**
     * /** frame solve prescribed f32 in consistent caller units.
     * Call for `rm_frame_frame_solve_prescribed_f32`.
     * @param model see the Java method
     * @param prescribed see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param prescribedLen see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frameSolvePrescribed(model: JFrame.FrameF32, prescribed: FloatArray, work: FloatArray, disp: FloatArray, react: FloatArray, prescribedLen: Long = prescribed.size.toLong(), workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.frameSolvePrescribed(model, prescribed, prescribedLen, work, workLen, disp, dispLen, react, reactLen)
    }

    /**
     * /** truss solve imposed f32 in consistent caller units.
     * Call for `rm_frame_truss_solve_imposed_f32`.
     * @param model see the Java method
     * @param strain see the Java method
     * @param prescribed see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param strainLen see the Java method
     * @param prescribedLen see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun trussSolveImposed(model: JFrame.TrussF32, strain: FloatArray, prescribed: FloatArray, work: FloatArray, disp: FloatArray, react: FloatArray, strainLen: Long = strain.size.toLong(), prescribedLen: Long = prescribed.size.toLong(), workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.trussSolveImposed(model, strain, strainLen, prescribed, prescribedLen, work, workLen, disp, dispLen, react, reactLen)
    }

    /**
     * /** bar forces imposed f32 in consistent caller units.
     * Call for `rm_frame_bar_forces_imposed_f32`.
     * @param model see the Java method
     * @param strain see the Java method
     * @param disp see the Java method
     * @param out see the Java method
     * @param strainLen see the Java method
     * @param dispLen see the Java method
     * @param outLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun barForcesImposed(model: JFrame.TrussF32, strain: FloatArray, disp: FloatArray, out: FloatArray, strainLen: Long = strain.size.toLong(), dispLen: Long = disp.size.toLong(), outLen: Long = out.size.toLong()): Unit {
        JFrame.barForcesImposed(model, strain, strainLen, disp, dispLen, out, outLen)
    }

    /**
     * /** frame solve p delta in consistent caller units.
     * Call for `rm_frame_frame_solve_p_delta`.
     * @param model see the Java method
     * @param maxIter see the Java method
     * @param tol number
     * @param axial see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param iterations see the Java method
     * @param axialLen see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frameSolvePDelta(model: JFrame.FrameModel, maxIter: Long, tol: Double, axial: DoubleArray, work: DoubleArray, disp: DoubleArray, react: DoubleArray, iterations: LongArray, axialLen: Long = axial.size.toLong(), workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.frameSolvePDelta(model, maxIter, tol, axial, axialLen, work, workLen, disp, dispLen, react, reactLen, iterations)
    }

    /**
     * /** frame solve p delta f32 in consistent caller units.
     * Call for `rm_frame_frame_solve_p_delta_f32`.
     * @param model see the Java method
     * @param maxIter see the Java method
     * @param tol number
     * @param axial see the Java method
     * @param work see the Java method
     * @param disp see the Java method
     * @param react see the Java method
     * @param iterations see the Java method
     * @param axialLen see the Java method
     * @param workLen see the Java method
     * @param dispLen see the Java method
     * @param reactLen see the Java method
     * @throws FrameException when the Java call rejects the input
     */
    fun frameSolvePDelta(model: JFrame.FrameF32, maxIter: Long, tol: Float, axial: FloatArray, work: FloatArray, disp: FloatArray, react: FloatArray, iterations: LongArray, axialLen: Long = axial.size.toLong(), workLen: Long = work.size.toLong(), dispLen: Long = disp.size.toLong(), reactLen: Long = react.size.toLong()): Unit {
        JFrame.frameSolvePDelta(model, maxIter, tol, axial, axialLen, work, workLen, disp, dispLen, react, reactLen, iterations)
    }

    /**
     * /** frame local stiffness with measured inputs (the plain call is above).
     * Call for `rm_frame_frame_local_stiffness_u`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param l length
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameLocalStiffness(e: Measured, a: Measured, i: Measured, l: Measured): NamedUncertain {
        return namedUncertain(JFrame.frameLocalStiffness(e.toJava(), a.toJava(), i.toJava(), l.toJava()), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** frame local stiffness with arrays and a correlation matrix.
     * Call for `rm_frame_frame_local_stiffness_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameLocalStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.frameLocalStiffnessPropagate(value, stdDev, corr), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** frame local geometric stiffness with measured inputs (the plain call is above).
     * Call for `rm_frame_frame_local_geometric_stiffness_u`.
     * @param n force
     * @param l length
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameLocalGeometricStiffness(n: Measured, l: Measured): NamedUncertain {
        return namedUncertain(JFrame.frameLocalGeometricStiffness(n.toJava(), l.toJava()), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** frame local geometric stiffness with arrays and a correlation matrix.
     * Call for `rm_frame_frame_local_geometric_stiffness_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameLocalGeometricStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.frameLocalGeometricStiffnessPropagate(value, stdDev, corr), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** released local stiffness with measured inputs (the plain call is above).
     * Call for `rm_frame_released_local_stiffness_u`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param l length
     * @param release release code
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun releasedLocalStiffness(e: Measured, a: Measured, i: Measured, l: Measured, release: Int = 0): NamedUncertain {
        return namedUncertain(JFrame.releasedLocalStiffness(e.toJava(), a.toJava(), i.toJava(), l.toJava(), release), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** released local stiffness with arrays and a correlation matrix.
     * Call for `rm_frame_released_local_stiffness_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @param release release code
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun releasedLocalStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, release: Int = 0): NamedUncertain {
        return namedUncertain(JFrame.releasedLocalStiffnessPropagate(value, stdDev, corr, release), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** timoshenko local stiffness with measured inputs (the plain call is above).
     * Call for `rm_frame_timoshenko_local_stiffness_u`.
     * @param e force per area
     * @param g force per area
     * @param a area
     * @param aShear area
     * @param i length to the fourth power
     * @param l length
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun timoshenkoLocalStiffness(e: Measured, g: Measured, a: Measured, aShear: Measured, i: Measured, l: Measured): NamedUncertain {
        return namedUncertain(JFrame.timoshenkoLocalStiffness(e.toJava(), g.toJava(), a.toJava(), aShear.toJava(), i.toJava(), l.toJava()), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** timoshenko local stiffness with arrays and a correlation matrix.
     * Call for `rm_frame_timoshenko_local_stiffness_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun timoshenkoLocalStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.timoshenkoLocalStiffnessPropagate(value, stdDev, corr), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** spring local stiffness with measured inputs (the plain call is above).
     * Call for `rm_frame_spring_local_stiffness_u`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param l length
     * @param k1 moment per radian
     * @param k2 moment per radian
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun springLocalStiffness(e: Measured, a: Measured, i: Measured, l: Measured, k1: Measured, k2: Measured): NamedUncertain {
        return namedUncertain(JFrame.springLocalStiffness(e.toJava(), a.toJava(), i.toJava(), l.toJava(), k1.toJava(), k2.toJava()), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** spring local stiffness with arrays and a correlation matrix.
     * Call for `rm_frame_spring_local_stiffness_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return u1_u1, u1_v1, u1_turn1, u1_u2, u1_v2, u1_turn2, v1_u1, v1_v1, v1_turn1, v1_u2, v1_v2, v1_turn2, turn1_u1, turn1_v1, turn1_turn1, turn1_u2, turn1_v2, turn1_turn2, u2_u1, u2_v1, u2_turn1, u2_u2, u2_v2, u2_turn2, v2_u1, v2_v1, v2_turn1, v2_u2, v2_v2, v2_turn2, turn2_u1, turn2_v1, turn2_turn1, turn2_u2, turn2_v2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun springLocalStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.springLocalStiffnessPropagate(value, stdDev, corr), listOf("u1_u1", "u1_v1", "u1_turn1", "u1_u2", "u1_v2", "u1_turn2", "v1_u1", "v1_v1", "v1_turn1", "v1_u2", "v1_v2", "v1_turn2", "turn1_u1", "turn1_v1", "turn1_turn1", "turn1_u2", "turn1_v2", "turn1_turn2", "u2_u1", "u2_v1", "u2_turn1", "u2_u2", "u2_v2", "u2_turn2", "v2_u1", "v2_v1", "v2_turn1", "v2_u2", "v2_v2", "v2_turn2", "turn2_u1", "turn2_v1", "turn2_turn1", "turn2_u2", "turn2_v2", "turn2_turn2"))
    }

    /**
     * /** inclined rotation with measured inputs (the plain call is above).
     * Call for `rm_frame_inclined_rotation_u`.
     * @param cos number
     * @param sin number
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8
     * @throws FrameException when the Java call rejects the input
     */
    fun inclinedRotation(cos: Measured, sin: Measured): NamedUncertain {
        return namedUncertain(JFrame.inclinedRotation(cos.toJava(), sin.toJava()), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8"))
    }

    /**
     * /** inclined rotation with arrays and a correlation matrix.
     * Call for `rm_frame_inclined_rotation_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8
     * @throws FrameException when the Java call rejects the input
     */
    fun inclinedRotationPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.inclinedRotationPropagate(value, stdDev, corr), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8"))
    }

    /**
     * /** fef uniform with measured inputs (the plain call is above).
     * Call for `rm_frame_fef_uniform_u`.
     * @param w force per length
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefUniform(w: Measured, l: Measured): NamedUncertain {
        return namedUncertain(JFrame.fefUniform(w.toJava(), l.toJava()), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef uniform with arrays and a correlation matrix.
     * Call for `rm_frame_fef_uniform_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefUniformPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.fefUniformPropagate(value, stdDev, corr), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef partial uniform with measured inputs (the plain call is above).
     * Call for `rm_frame_fef_partial_uniform_u`.
     * @param w force per length
     * @param a area
     * @param b see the Java method
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefPartialUniform(w: Measured, a: Measured, b: Measured, l: Measured): NamedUncertain {
        return namedUncertain(JFrame.fefPartialUniform(w.toJava(), a.toJava(), b.toJava(), l.toJava()), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef partial uniform with arrays and a correlation matrix.
     * Call for `rm_frame_fef_partial_uniform_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefPartialUniformPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.fefPartialUniformPropagate(value, stdDev, corr), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef point with measured inputs (the plain call is above).
     * Call for `rm_frame_fef_point_u`.
     * @param p force
     * @param a area
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefPoint(p: Measured, a: Measured, l: Measured): NamedUncertain {
        return namedUncertain(JFrame.fefPoint(p.toJava(), a.toJava(), l.toJava()), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef point with arrays and a correlation matrix.
     * Call for `rm_frame_fef_point_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefPointPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.fefPointPropagate(value, stdDev, corr), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef couple with measured inputs (the plain call is above).
     * Call for `rm_frame_fef_couple_u`.
     * @param m force times length
     * @param a area
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefCouple(m: Measured, a: Measured, l: Measured): NamedUncertain {
        return namedUncertain(JFrame.fefCouple(m.toJava(), a.toJava(), l.toJava()), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef couple with arrays and a correlation matrix.
     * Call for `rm_frame_fef_couple_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefCouplePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.fefCouplePropagate(value, stdDev, corr), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef linear with measured inputs (the plain call is above).
     * Call for `rm_frame_fef_linear_u`.
     * @param w1 force per length
     * @param w2 force per length
     * @param a area
     * @param b see the Java method
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefLinear(w1: Measured, w2: Measured, a: Measured, b: Measured, l: Measured): NamedUncertain {
        return namedUncertain(JFrame.fefLinear(w1.toJava(), w2.toJava(), a.toJava(), b.toJava(), l.toJava()), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef linear with arrays and a correlation matrix.
     * Call for `rm_frame_fef_linear_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefLinearPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.fefLinearPropagate(value, stdDev, corr), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef axial uniform with measured inputs (the plain call is above).
     * Call for `rm_frame_fef_axial_uniform_u`.
     * @param n force
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefAxialUniform(n: Measured, l: Measured): NamedUncertain {
        return namedUncertain(JFrame.fefAxialUniform(n.toJava(), l.toJava()), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef axial uniform with arrays and a correlation matrix.
     * Call for `rm_frame_fef_axial_uniform_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefAxialUniformPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.fefAxialUniformPropagate(value, stdDev, corr), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef axial point with measured inputs (the plain call is above).
     * Call for `rm_frame_fef_axial_point_u`.
     * @param p force
     * @param a area
     * @param l length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefAxialPoint(p: Measured, a: Measured, l: Measured): NamedUncertain {
        return namedUncertain(JFrame.fefAxialPoint(p.toJava(), a.toJava(), l.toJava()), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef axial point with arrays and a correlation matrix.
     * Call for `rm_frame_fef_axial_point_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefAxialPointPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.fefAxialPointPropagate(value, stdDev, corr), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef thermal with measured inputs (the plain call is above).
     * Call for `rm_frame_fef_thermal_u`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param alpha per temperature
     * @param dt temperature
     * @param dtGrad temperature per length
     * @param depth length
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefThermal(e: Measured, a: Measured, i: Measured, alpha: Measured, dt: Measured, dtGrad: Measured, depth: Measured): NamedUncertain {
        return namedUncertain(JFrame.fefThermal(e.toJava(), a.toJava(), i.toJava(), alpha.toJava(), dt.toJava(), dtGrad.toJava(), depth.toJava()), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** fef thermal with arrays and a correlation matrix.
     * Call for `rm_frame_fef_thermal_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun fefThermalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.fefThermalPropagate(value, stdDev, corr), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** frame3d local stiffness with measured inputs (the plain call is above).
     * Call for `rm_frame_frame3d_local_stiffness_u`.
     * @param e force per area
     * @param g force per area
     * @param area area
     * @param iy length to the fourth power
     * @param iz length to the fourth power
     * @param j length to the fourth power
     * @param l length
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dLocalStiffness(e: Measured, g: Measured, area: Measured, iy: Measured, iz: Measured, j: Measured, l: Measured): NamedUncertain {
        return namedUncertain(JFrame.frame3dLocalStiffness(e.toJava(), g.toJava(), area.toJava(), iy.toJava(), iz.toJava(), j.toJava(), l.toJava()), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9", "v10", "v11", "v12", "v13", "v14", "v15", "v16", "v17", "v18", "v19", "v20", "v21", "v22", "v23", "v24", "v25", "v26", "v27", "v28", "v29", "v30", "v31", "v32", "v33", "v34", "v35", "v36", "v37", "v38", "v39", "v40", "v41", "v42", "v43", "v44", "v45", "v46", "v47", "v48", "v49", "v50", "v51", "v52", "v53", "v54", "v55", "v56", "v57", "v58", "v59", "v60", "v61", "v62", "v63", "v64", "v65", "v66", "v67", "v68", "v69", "v70", "v71", "v72", "v73", "v74", "v75", "v76", "v77", "v78", "v79", "v80", "v81", "v82", "v83", "v84", "v85", "v86", "v87", "v88", "v89", "v90", "v91", "v92", "v93", "v94", "v95", "v96", "v97", "v98", "v99", "v100", "v101", "v102", "v103", "v104", "v105", "v106", "v107", "v108", "v109", "v110", "v111", "v112", "v113", "v114", "v115", "v116", "v117", "v118", "v119", "v120", "v121", "v122", "v123", "v124", "v125", "v126", "v127", "v128", "v129", "v130", "v131", "v132", "v133", "v134", "v135", "v136", "v137", "v138", "v139", "v140", "v141", "v142", "v143"))
    }

    /**
     * /** frame3d local stiffness with arrays and a correlation matrix.
     * Call for `rm_frame_frame3d_local_stiffness_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dLocalStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.frame3dLocalStiffnessPropagate(value, stdDev, corr), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9", "v10", "v11", "v12", "v13", "v14", "v15", "v16", "v17", "v18", "v19", "v20", "v21", "v22", "v23", "v24", "v25", "v26", "v27", "v28", "v29", "v30", "v31", "v32", "v33", "v34", "v35", "v36", "v37", "v38", "v39", "v40", "v41", "v42", "v43", "v44", "v45", "v46", "v47", "v48", "v49", "v50", "v51", "v52", "v53", "v54", "v55", "v56", "v57", "v58", "v59", "v60", "v61", "v62", "v63", "v64", "v65", "v66", "v67", "v68", "v69", "v70", "v71", "v72", "v73", "v74", "v75", "v76", "v77", "v78", "v79", "v80", "v81", "v82", "v83", "v84", "v85", "v86", "v87", "v88", "v89", "v90", "v91", "v92", "v93", "v94", "v95", "v96", "v97", "v98", "v99", "v100", "v101", "v102", "v103", "v104", "v105", "v106", "v107", "v108", "v109", "v110", "v111", "v112", "v113", "v114", "v115", "v116", "v117", "v118", "v119", "v120", "v121", "v122", "v123", "v124", "v125", "v126", "v127", "v128", "v129", "v130", "v131", "v132", "v133", "v134", "v135", "v136", "v137", "v138", "v139", "v140", "v141", "v142", "v143"))
    }

    /**
     * /** frame3d amplify p delta af with measured inputs (the plain call is above).
     * Call for `rm_frame_frame3d_amplify_p_delta_af_u`.
     * @param firstOrder see the Java method
     * @param p force
     * @param pCr see the Java method
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dAmplifyPDeltaAf(firstOrder: Measured, p: Measured, pCr: Measured): NamedUncertain {
        return namedUncertain(JFrame.frame3dAmplifyPDeltaAf(firstOrder.toJava(), p.toJava(), pCr.toJava()), null)
    }

    /**
     * /** frame3d amplify p delta af with arrays and a correlation matrix.
     * Call for `rm_frame_frame3d_amplify_p_delta_af_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return the Java result
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dAmplifyPDeltaAfPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.frame3dAmplifyPDeltaAfPropagate(value, stdDev, corr), null)
    }

    /**
     * /** frame global stiffness with measured inputs (the plain call is above).
     * Call for `rm_frame_frame_global_stiffness_u`.
     * @param e force per area
     * @param a area
     * @param i length to the fourth power
     * @param s0 see the Java method
     * @param s1 see the Java method
     * @param t0 see the Java method
     * @param t1 see the Java method
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameGlobalStiffness(e: Measured, a: Measured, i: Measured, s0: Measured, s1: Measured, t0: Measured, t1: Measured): NamedUncertain {
        return namedUncertain(JFrame.frameGlobalStiffness(e.toJava(), a.toJava(), i.toJava(), s0.toJava(), s1.toJava(), t0.toJava(), t1.toJava()), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** frame global stiffness with arrays and a correlation matrix.
     * Call for `rm_frame_frame_global_stiffness_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameGlobalStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.frameGlobalStiffnessPropagate(value, stdDev, corr), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** truss global stiffness with measured inputs (the plain call is above).
     * Call for `rm_frame_truss_global_stiffness_u`.
     * @param e force per area
     * @param a area
     * @param s0 see the Java method
     * @param s1 see the Java method
     * @param t0 see the Java method
     * @param t1 see the Java method
     * @return x1_x1, x1_y1, x1_x2, x1_y2, y1_x1, y1_y1, y1_x2, y1_y2, x2_x1, x2_y1, x2_x2, x2_y2, y2_x1, y2_y1, y2_x2, y2_y2
     * @throws FrameException when the Java call rejects the input
     */
    fun trussGlobalStiffness(e: Measured, a: Measured, s0: Measured, s1: Measured, t0: Measured, t1: Measured): NamedUncertain {
        return namedUncertain(JFrame.trussGlobalStiffness(e.toJava(), a.toJava(), s0.toJava(), s1.toJava(), t0.toJava(), t1.toJava()), listOf("x1_x1", "x1_y1", "x1_x2", "x1_y2", "y1_x1", "y1_y1", "y1_x2", "y1_y2", "x2_x1", "x2_y1", "x2_x2", "x2_y2", "y2_x1", "y2_y1", "y2_x2", "y2_y2"))
    }

    /**
     * /** truss global stiffness with arrays and a correlation matrix.
     * Call for `rm_frame_truss_global_stiffness_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return x1_x1, x1_y1, x1_x2, x1_y2, y1_x1, y1_y1, y1_x2, y1_y2, x2_x1, x2_y1, x2_x2, x2_y2, y2_x1, y2_y1, y2_x2, y2_y2
     * @throws FrameException when the Java call rejects the input
     */
    fun trussGlobalStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.trussGlobalStiffnessPropagate(value, stdDev, corr), listOf("x1_x1", "x1_y1", "x1_x2", "x1_y2", "y1_x1", "y1_y1", "y1_x2", "y1_y2", "x2_x1", "x2_y1", "x2_x2", "x2_y2", "y2_x1", "y2_y1", "y2_x2", "y2_y2"))
    }

    /**
     * /** frame global geometric stiffness with measured inputs (the plain call is above).
     * Call for `rm_frame_frame_global_geometric_stiffness_u`.
     * @param n force
     * @param s0 see the Java method
     * @param s1 see the Java method
     * @param t0 see the Java method
     * @param t1 see the Java method
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameGlobalGeometricStiffness(n: Measured, s0: Measured, s1: Measured, t0: Measured, t1: Measured): NamedUncertain {
        return namedUncertain(JFrame.frameGlobalGeometricStiffness(n.toJava(), s0.toJava(), s1.toJava(), t0.toJava(), t1.toJava()), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** frame global geometric stiffness with arrays and a correlation matrix.
     * Call for `rm_frame_frame_global_geometric_stiffness_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun frameGlobalGeometricStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.frameGlobalGeometricStiffnessPropagate(value, stdDev, corr), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** frame3d global stiffness with measured inputs (the plain call is above).
     * Call for `rm_frame_frame3d_global_stiffness_u`.
     * @param e force per area
     * @param g force per area
     * @param area area
     * @param iy length to the fourth power
     * @param iz length to the fourth power
     * @param j length to the fourth power
     * @param s0 see the Java method
     * @param s1 see the Java method
     * @param s2 see the Java method
     * @param t0 see the Java method
     * @param t1 see the Java method
     * @param t2 see the Java method
     * @param u0 see the Java method
     * @param u1 see the Java method
     * @param u2 see the Java method
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dGlobalStiffness(e: Measured, g: Measured, area: Measured, iy: Measured, iz: Measured, j: Measured, s0: Measured, s1: Measured, s2: Measured, t0: Measured, t1: Measured, t2: Measured, u0: Measured, u1: Measured, u2: Measured): NamedUncertain {
        return namedUncertain(JFrame.frame3dGlobalStiffness(e.toJava(), g.toJava(), area.toJava(), iy.toJava(), iz.toJava(), j.toJava(), s0.toJava(), s1.toJava(), s2.toJava(), t0.toJava(), t1.toJava(), t2.toJava(), u0.toJava(), u1.toJava(), u2.toJava()), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9", "v10", "v11", "v12", "v13", "v14", "v15", "v16", "v17", "v18", "v19", "v20", "v21", "v22", "v23", "v24", "v25", "v26", "v27", "v28", "v29", "v30", "v31", "v32", "v33", "v34", "v35", "v36", "v37", "v38", "v39", "v40", "v41", "v42", "v43", "v44", "v45", "v46", "v47", "v48", "v49", "v50", "v51", "v52", "v53", "v54", "v55", "v56", "v57", "v58", "v59", "v60", "v61", "v62", "v63", "v64", "v65", "v66", "v67", "v68", "v69", "v70", "v71", "v72", "v73", "v74", "v75", "v76", "v77", "v78", "v79", "v80", "v81", "v82", "v83", "v84", "v85", "v86", "v87", "v88", "v89", "v90", "v91", "v92", "v93", "v94", "v95", "v96", "v97", "v98", "v99", "v100", "v101", "v102", "v103", "v104", "v105", "v106", "v107", "v108", "v109", "v110", "v111", "v112", "v113", "v114", "v115", "v116", "v117", "v118", "v119", "v120", "v121", "v122", "v123", "v124", "v125", "v126", "v127", "v128", "v129", "v130", "v131", "v132", "v133", "v134", "v135", "v136", "v137", "v138", "v139", "v140", "v141", "v142", "v143"))
    }

    /**
     * /** frame3d global stiffness with arrays and a correlation matrix.
     * Call for `rm_frame_frame3d_global_stiffness_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143
     * @throws FrameException when the Java call rejects the input
     */
    fun frame3dGlobalStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.frame3dGlobalStiffnessPropagate(value, stdDev, corr), listOf("v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9", "v10", "v11", "v12", "v13", "v14", "v15", "v16", "v17", "v18", "v19", "v20", "v21", "v22", "v23", "v24", "v25", "v26", "v27", "v28", "v29", "v30", "v31", "v32", "v33", "v34", "v35", "v36", "v37", "v38", "v39", "v40", "v41", "v42", "v43", "v44", "v45", "v46", "v47", "v48", "v49", "v50", "v51", "v52", "v53", "v54", "v55", "v56", "v57", "v58", "v59", "v60", "v61", "v62", "v63", "v64", "v65", "v66", "v67", "v68", "v69", "v70", "v71", "v72", "v73", "v74", "v75", "v76", "v77", "v78", "v79", "v80", "v81", "v82", "v83", "v84", "v85", "v86", "v87", "v88", "v89", "v90", "v91", "v92", "v93", "v94", "v95", "v96", "v97", "v98", "v99", "v100", "v101", "v102", "v103", "v104", "v105", "v106", "v107", "v108", "v109", "v110", "v111", "v112", "v113", "v114", "v115", "v116", "v117", "v118", "v119", "v120", "v121", "v122", "v123", "v124", "v125", "v126", "v127", "v128", "v129", "v130", "v131", "v132", "v133", "v134", "v135", "v136", "v137", "v138", "v139", "v140", "v141", "v142", "v143"))
    }

    /**
     * /** local load with measured inputs (the plain call is above).
     * Call for `rm_frame_local_load_u`.
     * @param qx force per length
     * @param qy force per length
     * @param s0 see the Java method
     * @param s1 see the Java method
     * @param t0 see the Java method
     * @param t1 see the Java method
     * @return along, across
     * @throws FrameException when the Java call rejects the input
     */
    fun localLoad(qx: Measured, qy: Measured, s0: Measured, s1: Measured, t0: Measured, t1: Measured): NamedUncertain {
        return namedUncertain(JFrame.localLoad(qx.toJava(), qy.toJava(), s0.toJava(), s1.toJava(), t0.toJava(), t1.toJava()), listOf("along", "across"))
    }

    /**
     * /** local load with arrays and a correlation matrix.
     * Call for `rm_frame_local_load_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return along, across
     * @throws FrameException when the Java call rejects the input
     */
    fun localLoadPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.localLoadPropagate(value, stdDev, corr), listOf("along", "across"))
    }

    /**
     * /** projected load with measured inputs (the plain call is above).
     * Call for `rm_frame_projected_load_u`.
     * @param qy force per length
     * @param s0 see the Java method
     * @param s1 see the Java method
     * @param t0 see the Java method
     * @param t1 see the Java method
     * @return along, across
     * @throws FrameException when the Java call rejects the input
     */
    fun projectedLoad(qy: Measured, s0: Measured, s1: Measured, t0: Measured, t1: Measured): NamedUncertain {
        return namedUncertain(JFrame.projectedLoad(qy.toJava(), s0.toJava(), s1.toJava(), t0.toJava(), t1.toJava()), listOf("along", "across"))
    }

    /**
     * /** projected load with arrays and a correlation matrix.
     * Call for `rm_frame_projected_load_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return along, across
     * @throws FrameException when the Java call rejects the input
     */
    fun projectedLoadPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.projectedLoadPropagate(value, stdDev, corr), listOf("along", "across"))
    }

    /**
     * /** timoshenko global stiffness with measured inputs (the plain call is above).
     * Call for `rm_frame_timoshenko_global_stiffness_u`.
     * @param e force per area
     * @param g force per area
     * @param a area
     * @param aShear area
     * @param i length to the fourth power
     * @param s0 see the Java method
     * @param s1 see the Java method
     * @param t0 see the Java method
     * @param t1 see the Java method
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun timoshenkoGlobalStiffness(e: Measured, g: Measured, a: Measured, aShear: Measured, i: Measured, s0: Measured, s1: Measured, t0: Measured, t1: Measured): NamedUncertain {
        return namedUncertain(JFrame.timoshenkoGlobalStiffness(e.toJava(), g.toJava(), a.toJava(), aShear.toJava(), i.toJava(), s0.toJava(), s1.toJava(), t0.toJava(), t1.toJava()), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** timoshenko global stiffness with arrays and a correlation matrix.
     * Call for `rm_frame_timoshenko_global_stiffness_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return x1_x1, x1_y1, x1_turn1, x1_x2, x1_y2, x1_turn2, y1_x1, y1_y1, y1_turn1, y1_x2, y1_y2, y1_turn2, turn1_x1, turn1_y1, turn1_turn1, turn1_x2, turn1_y2, turn1_turn2, x2_x1, x2_y1, x2_turn1, x2_x2, x2_y2, x2_turn2, y2_x1, y2_y1, y2_turn1, y2_x2, y2_y2, y2_turn2, turn2_x1, turn2_y1, turn2_turn1, turn2_x2, turn2_y2, turn2_turn2
     * @throws FrameException when the Java call rejects the input
     */
    fun timoshenkoGlobalStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.timoshenkoGlobalStiffnessPropagate(value, stdDev, corr), listOf("x1_x1", "x1_y1", "x1_turn1", "x1_x2", "x1_y2", "x1_turn2", "y1_x1", "y1_y1", "y1_turn1", "y1_x2", "y1_y2", "y1_turn2", "turn1_x1", "turn1_y1", "turn1_turn1", "turn1_x2", "turn1_y2", "turn1_turn2", "x2_x1", "x2_y1", "x2_turn1", "x2_x2", "x2_y2", "x2_turn2", "y2_x1", "y2_y1", "y2_turn1", "y2_x2", "y2_y2", "y2_turn2", "turn2_x1", "turn2_y1", "turn2_turn1", "turn2_x2", "turn2_y2", "turn2_turn2"))
    }

    /**
     * /** released fixed end with measured inputs (the plain call is above).
     * Call for `rm_frame_released_fixed_end_u`.
     * @param l length
     * @param f0 see the Java method
     * @param f1 see the Java method
     * @param f2 see the Java method
     * @param f3 see the Java method
     * @param f4 see the Java method
     * @param f5 see the Java method
     * @param release release code
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun releasedFixedEnd(l: Measured, f0: Measured, f1: Measured, f2: Measured, f3: Measured, f4: Measured, f5: Measured, release: Int = 0): NamedUncertain {
        return namedUncertain(JFrame.releasedFixedEnd(l.toJava(), f0.toJava(), f1.toJava(), f2.toJava(), f3.toJava(), f4.toJava(), f5.toJava(), release), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** released fixed end with arrays and a correlation matrix.
     * Call for `rm_frame_released_fixed_end_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @param release release code
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun releasedFixedEndPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null, release: Int = 0): NamedUncertain {
        return namedUncertain(JFrame.releasedFixedEndPropagate(value, stdDev, corr, release), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** spring fixed end with measured inputs (the plain call is above).
     * Call for `rm_frame_spring_fixed_end_u`.
     * @param e force per area
     * @param i length to the fourth power
     * @param l length
     * @param k1 moment per radian
     * @param k2 moment per radian
     * @param f0 see the Java method
     * @param f1 see the Java method
     * @param f2 see the Java method
     * @param f3 see the Java method
     * @param f4 see the Java method
     * @param f5 see the Java method
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun springFixedEnd(e: Measured, i: Measured, l: Measured, k1: Measured, k2: Measured, f0: Measured, f1: Measured, f2: Measured, f3: Measured, f4: Measured, f5: Measured): NamedUncertain {
        return namedUncertain(JFrame.springFixedEnd(e.toJava(), i.toJava(), l.toJava(), k1.toJava(), k2.toJava(), f0.toJava(), f1.toJava(), f2.toJava(), f3.toJava(), f4.toJava(), f5.toJava()), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** spring fixed end with arrays and a correlation matrix.
     * Call for `rm_frame_spring_fixed_end_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n1, v1, m1, n2, v2, m2
     * @throws FrameException when the Java call rejects the input
     */
    fun springFixedEndPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.springFixedEndPropagate(value, stdDev, corr), listOf("n1", "v1", "m1", "n2", "v2", "m2"))
    }

    /**
     * /** section forces with measured inputs (the plain call is above).
     * Call for `rm_frame_section_forces_u`.
     * @param q0 see the Java method
     * @param q1 see the Java method
     * @param q2 see the Java method
     * @param q3 see the Java method
     * @param q4 see the Java method
     * @param q5 see the Java method
     * @param w force per length
     * @param n force
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForces(q0: Measured, q1: Measured, q2: Measured, q3: Measured, q4: Measured, q5: Measured, w: Measured, n: Measured, l: Measured, x: Measured): NamedUncertain {
        return namedUncertain(JFrame.sectionForces(q0.toJava(), q1.toJava(), q2.toJava(), q3.toJava(), q4.toJava(), q5.toJava(), w.toJava(), n.toJava(), l.toJava(), x.toJava()), listOf("n", "v", "m"))
    }

    /**
     * /** section forces with arrays and a correlation matrix.
     * Call for `rm_frame_section_forces_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.sectionForcesPropagate(value, stdDev, corr), listOf("n", "v", "m"))
    }

    /**
     * /** section deflection with measured inputs (the plain call is above).
     * Call for `rm_frame_section_deflection_u`.
     * @param d0 see the Java method
     * @param d1 see the Java method
     * @param d2 see the Java method
     * @param d3 see the Java method
     * @param d4 see the Java method
     * @param d5 see the Java method
     * @param e force per area
     * @param i length to the fourth power
     * @param w force per length
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflection(d0: Measured, d1: Measured, d2: Measured, d3: Measured, d4: Measured, d5: Measured, e: Measured, i: Measured, w: Measured, l: Measured, x: Measured): NamedUncertain {
        return namedUncertain(JFrame.sectionDeflection(d0.toJava(), d1.toJava(), d2.toJava(), d3.toJava(), d4.toJava(), d5.toJava(), e.toJava(), i.toJava(), w.toJava(), l.toJava(), x.toJava()), listOf("u", "v"))
    }

    /**
     * /** section deflection with arrays and a correlation matrix.
     * Call for `rm_frame_section_deflection_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.sectionDeflectionPropagate(value, stdDev, corr), listOf("u", "v"))
    }

    /**
     * /** section forces point with measured inputs (the plain call is above).
     * Call for `rm_frame_section_forces_point_u`.
     * @param q0 see the Java method
     * @param q1 see the Java method
     * @param q2 see the Java method
     * @param q3 see the Java method
     * @param q4 see the Java method
     * @param q5 see the Java method
     * @param p force
     * @param a area
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesPoint(q0: Measured, q1: Measured, q2: Measured, q3: Measured, q4: Measured, q5: Measured, p: Measured, a: Measured, l: Measured, x: Measured): NamedUncertain {
        return namedUncertain(JFrame.sectionForcesPoint(q0.toJava(), q1.toJava(), q2.toJava(), q3.toJava(), q4.toJava(), q5.toJava(), p.toJava(), a.toJava(), l.toJava(), x.toJava()), listOf("n", "v", "m"))
    }

    /**
     * /** section forces point with arrays and a correlation matrix.
     * Call for `rm_frame_section_forces_point_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesPointPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.sectionForcesPointPropagate(value, stdDev, corr), listOf("n", "v", "m"))
    }

    /**
     * /** section forces couple with measured inputs (the plain call is above).
     * Call for `rm_frame_section_forces_couple_u`.
     * @param q0 see the Java method
     * @param q1 see the Java method
     * @param q2 see the Java method
     * @param q3 see the Java method
     * @param q4 see the Java method
     * @param q5 see the Java method
     * @param m force times length
     * @param a area
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesCouple(q0: Measured, q1: Measured, q2: Measured, q3: Measured, q4: Measured, q5: Measured, m: Measured, a: Measured, l: Measured, x: Measured): NamedUncertain {
        return namedUncertain(JFrame.sectionForcesCouple(q0.toJava(), q1.toJava(), q2.toJava(), q3.toJava(), q4.toJava(), q5.toJava(), m.toJava(), a.toJava(), l.toJava(), x.toJava()), listOf("n", "v", "m"))
    }

    /**
     * /** section forces couple with arrays and a correlation matrix.
     * Call for `rm_frame_section_forces_couple_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesCouplePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.sectionForcesCouplePropagate(value, stdDev, corr), listOf("n", "v", "m"))
    }

    /**
     * /** section forces linear with measured inputs (the plain call is above).
     * Call for `rm_frame_section_forces_linear_u`.
     * @param q0 see the Java method
     * @param q1 see the Java method
     * @param q2 see the Java method
     * @param q3 see the Java method
     * @param q4 see the Java method
     * @param q5 see the Java method
     * @param w1 force per length
     * @param w2 force per length
     * @param a area
     * @param b see the Java method
     * @param l length
     * @param x length
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesLinear(q0: Measured, q1: Measured, q2: Measured, q3: Measured, q4: Measured, q5: Measured, w1: Measured, w2: Measured, a: Measured, b: Measured, l: Measured, x: Measured): NamedUncertain {
        return namedUncertain(JFrame.sectionForcesLinear(q0.toJava(), q1.toJava(), q2.toJava(), q3.toJava(), q4.toJava(), q5.toJava(), w1.toJava(), w2.toJava(), a.toJava(), b.toJava(), l.toJava(), x.toJava()), listOf("n", "v", "m"))
    }

    /**
     * /** section forces linear with arrays and a correlation matrix.
     * Call for `rm_frame_section_forces_linear_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return n, v, m
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionForcesLinearPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.sectionForcesLinearPropagate(value, stdDev, corr), listOf("n", "v", "m"))
    }

    /**
     * /** section deflection point with measured inputs (the plain call is above).
     * Call for `rm_frame_section_deflection_point_u`.
     * @param d0 see the Java method
     * @param d1 see the Java method
     * @param d2 see the Java method
     * @param d3 see the Java method
     * @param d4 see the Java method
     * @param d5 see the Java method
     * @param e force per area
     * @param i length to the fourth power
     * @param p force
     * @param a area
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionPoint(d0: Measured, d1: Measured, d2: Measured, d3: Measured, d4: Measured, d5: Measured, e: Measured, i: Measured, p: Measured, a: Measured, l: Measured, x: Measured): NamedUncertain {
        return namedUncertain(JFrame.sectionDeflectionPoint(d0.toJava(), d1.toJava(), d2.toJava(), d3.toJava(), d4.toJava(), d5.toJava(), e.toJava(), i.toJava(), p.toJava(), a.toJava(), l.toJava(), x.toJava()), listOf("u", "v"))
    }

    /**
     * /** section deflection point with arrays and a correlation matrix.
     * Call for `rm_frame_section_deflection_point_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionPointPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.sectionDeflectionPointPropagate(value, stdDev, corr), listOf("u", "v"))
    }

    /**
     * /** section deflection couple with measured inputs (the plain call is above).
     * Call for `rm_frame_section_deflection_couple_u`.
     * @param d0 see the Java method
     * @param d1 see the Java method
     * @param d2 see the Java method
     * @param d3 see the Java method
     * @param d4 see the Java method
     * @param d5 see the Java method
     * @param e force per area
     * @param i length to the fourth power
     * @param m force times length
     * @param a area
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionCouple(d0: Measured, d1: Measured, d2: Measured, d3: Measured, d4: Measured, d5: Measured, e: Measured, i: Measured, m: Measured, a: Measured, l: Measured, x: Measured): NamedUncertain {
        return namedUncertain(JFrame.sectionDeflectionCouple(d0.toJava(), d1.toJava(), d2.toJava(), d3.toJava(), d4.toJava(), d5.toJava(), e.toJava(), i.toJava(), m.toJava(), a.toJava(), l.toJava(), x.toJava()), listOf("u", "v"))
    }

    /**
     * /** section deflection couple with arrays and a correlation matrix.
     * Call for `rm_frame_section_deflection_couple_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionCouplePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.sectionDeflectionCouplePropagate(value, stdDev, corr), listOf("u", "v"))
    }

    /**
     * /** section deflection linear with measured inputs (the plain call is above).
     * Call for `rm_frame_section_deflection_linear_u`.
     * @param d0 see the Java method
     * @param d1 see the Java method
     * @param d2 see the Java method
     * @param d3 see the Java method
     * @param d4 see the Java method
     * @param d5 see the Java method
     * @param e force per area
     * @param i length to the fourth power
     * @param w1 force per length
     * @param w2 force per length
     * @param a area
     * @param b see the Java method
     * @param l length
     * @param x length
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionLinear(d0: Measured, d1: Measured, d2: Measured, d3: Measured, d4: Measured, d5: Measured, e: Measured, i: Measured, w1: Measured, w2: Measured, a: Measured, b: Measured, l: Measured, x: Measured): NamedUncertain {
        return namedUncertain(JFrame.sectionDeflectionLinear(d0.toJava(), d1.toJava(), d2.toJava(), d3.toJava(), d4.toJava(), d5.toJava(), e.toJava(), i.toJava(), w1.toJava(), w2.toJava(), a.toJava(), b.toJava(), l.toJava(), x.toJava()), listOf("u", "v"))
    }

    /**
     * /** section deflection linear with arrays and a correlation matrix.
     * Call for `rm_frame_section_deflection_linear_propagate`.
     * @param value number
     * @param stdDev standard deviation
     * @param corr correlation
     * @return u, v
     * @throws FrameException when the Java call rejects the input
     */
    fun sectionDeflectionLinearPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): NamedUncertain {
        return namedUncertain(JFrame.sectionDeflectionLinearPropagate(value, stdDev, corr), listOf("u", "v"))
    }

}
