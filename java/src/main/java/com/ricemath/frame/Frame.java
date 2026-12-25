package com.ricemath.frame;

/** Linear elastic mechanics over the C library. Use consistent units. */
public final class Frame {
    private Frame() { }
    /** C model value.
     * @param start start in consistent caller units
     * @param end end in consistent caller units
     * @param e e in consistent caller units
     * @param area area in consistent caller units
     */
    public record Bar(long start, long end, double e, double area) { }
    /** C model value.
     * @param start start in consistent caller units
     * @param end end in consistent caller units
     * @param e e in consistent caller units
     * @param area area in consistent caller units
     */
    public record BarF32(long start, long end, float e, float area) { }
    /** C model value.
     * @param start start in consistent caller units
     * @param end end in consistent caller units
     * @param e e in consistent caller units
     * @param area area in consistent caller units
     * @param inertia inertia in consistent caller units
     * @param release release in consistent caller units
     */
    public record Member(long start, long end, double e, double area, double inertia, int release) { }
    /** C model value.
     * @param start start in consistent caller units
     * @param end end in consistent caller units
     * @param e e in consistent caller units
     * @param area area in consistent caller units
     * @param inertia inertia in consistent caller units
     * @param release release in consistent caller units
     */
    public record MemberF32(long start, long end, float e, float area, float inertia, int release) { }
    /** C model value.
     * @param node node in consistent caller units
     * @param fix fix in consistent caller units
     * @param spring spring in consistent caller units
     */
    public record Support(long node, int[] fix, double[] spring) { }
    /** C model value.
     * @param node node in consistent caller units
     * @param fix fix in consistent caller units
     * @param spring spring in consistent caller units
     */
    public record SupportF32(long node, int[] fix, float[] spring) { }
    /** C model value.
     * @param node node in consistent caller units
     * @param force force in consistent caller units
     */
    public record NodalLoad(long node, double[] force) { }
    /** C model value.
     * @param node node in consistent caller units
     * @param force force in consistent caller units
     */
    public record NodalLoadF32(long node, float[] force) { }
    /** C model value.
     * @param member member in consistent caller units
     * @param fef fef in consistent caller units
     */
    public record MemberLoad(long member, double[] fef) { }
    /** C model value.
     * @param member member in consistent caller units
     * @param fef fef in consistent caller units
     */
    public record MemberLoadF32(long member, float[] fef) { }
    /** C model value.
     * @param nodes flat x,y coordinates
     * @param bars bars in consistent caller units
     * @param supports supports in consistent caller units
     * @param loads loads in consistent caller units
     */
    public record Truss(double[] nodes, Bar[] bars, Support[] supports, NodalLoad[] loads) { }
    /** C model value.
     * @param nodes flat x,y coordinates
     * @param bars bars in consistent caller units
     * @param supports supports in consistent caller units
     * @param loads loads in consistent caller units
     */
    public record TrussF32(float[] nodes, BarF32[] bars, SupportF32[] supports, NodalLoadF32[] loads) { }
    /** C model value.
     * @param nodes flat x,y coordinates
     * @param members members in consistent caller units
     * @param supports supports in consistent caller units
     * @param loads loads in consistent caller units
     * @param memberLoads member loads in consistent caller units
     */
    public record FrameModel(double[] nodes, Member[] members, Support[] supports, NodalLoad[] loads, MemberLoad[] memberLoads) { }
    /** C model value.
     * @param nodes flat x,y coordinates
     * @param members members in consistent caller units
     * @param supports supports in consistent caller units
     * @param loads loads in consistent caller units
     * @param memberLoads member loads in consistent caller units
     */
    public record FrameF32(float[] nodes, MemberF32[] members, SupportF32[] supports, NodalLoadF32[] loads, MemberLoadF32[] memberLoads) { }
    /** Error category decoded from a C error code.
     * @param code encoded C error
     * @return category */
    public static FrameException.Kind errorKind(int code) { return FrameException.Kind.from(Native.fixedInt("error_kind", code)); }
    /** Error category name.
     * @param code encoded C error
     * @return name */
    public static String errorKindName(int code) { return Native.fixedString("error_kind_name", code); }
    /** Library version.
     * @return version */
    public static String version() { return Native.fixedString("version"); }
    /** frame local stiffness in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] frameLocalStiffness(double e, double a, double i, double l) {
        double[] out = new double[36];
        Native.requireLength(out, 36, "out");
        Native.call("frame_local_stiffness", "ddddP", e, a, i, l, out);
        return out;
    }
    /** frame local stiffness f32 in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] frameLocalStiffness(float e, float a, float i, float l) {
        float[] out = new float[36];
        Native.requireLength(out, 36, "out");
        Native.call("frame_local_stiffness_f32", "ffffP", e, a, i, l, out);
        return out;
    }
    /** frame global stiffness in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] frameGlobalStiffness(double e, double a, double i, double[] start, double[] end) {
        double[] out = new double[36];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 36, "out");
        Native.call("frame_global_stiffness", "dddPPP", e, a, i, start, end, out);
        return out;
    }
    /** frame global stiffness f32 in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] frameGlobalStiffness(float e, float a, float i, float[] start, float[] end) {
        float[] out = new float[36];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 36, "out");
        Native.call("frame_global_stiffness_f32", "fffPPP", e, a, i, start, end, out);
        return out;
    }
    /** truss global stiffness in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] trussGlobalStiffness(double e, double a, double[] start, double[] end) {
        double[] out = new double[16];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 16, "out");
        Native.call("truss_global_stiffness", "ddPPP", e, a, start, end, out);
        return out;
    }
    /** truss global stiffness f32 in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] trussGlobalStiffness(float e, float a, float[] start, float[] end) {
        float[] out = new float[16];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 16, "out");
        Native.call("truss_global_stiffness_f32", "ffPPP", e, a, start, end, out);
        return out;
    }
    /** released local stiffness in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param release release (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] releasedLocalStiffness(double e, double a, double i, double l, int release) {
        double[] out = new double[36];
        Native.requireLength(out, 36, "out");
        Native.call("released_local_stiffness", "ddddiP", e, a, i, l, release, out);
        return out;
    }
    /** released local stiffness f32 in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param release release (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] releasedLocalStiffness(float e, float a, float i, float l, int release) {
        float[] out = new float[36];
        Native.requireLength(out, 36, "out");
        Native.call("released_local_stiffness_f32", "ffffiP", e, a, i, l, release, out);
        return out;
    }
    /** released fixed end in consistent caller units.
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param fef fef (arrays use C row-major order; lengths are counts)
     * @param release release (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] releasedFixedEnd(double l, double[] fef, int release) {
        double[] out = new double[6];
        Native.requireLength(fef, 6, "fef");
        Native.requireLength(out, 6, "out");
        Native.call("released_fixed_end", "dPiP", l, fef, release, out);
        return out;
    }
    /** released fixed end f32 in consistent caller units.
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param fef fef (arrays use C row-major order; lengths are counts)
     * @param release release (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] releasedFixedEnd(float l, float[] fef, int release) {
        float[] out = new float[6];
        Native.requireLength(fef, 6, "fef");
        Native.requireLength(out, 6, "out");
        Native.call("released_fixed_end_f32", "fPiP", l, fef, release, out);
        return out;
    }
    /** local load in consistent caller units.
     * @param qx qx (arrays use C row-major order; lengths are counts)
     * @param qy qy (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] localLoad(double qx, double qy, double[] start, double[] end) {
        double[] out = new double[2];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 2, "out");
        Native.call("local_load", "ddPPP", qx, qy, start, end, out);
        return out;
    }
    /** local load f32 in consistent caller units.
     * @param qx qx (arrays use C row-major order; lengths are counts)
     * @param qy qy (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] localLoad(float qx, float qy, float[] start, float[] end) {
        float[] out = new float[2];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 2, "out");
        Native.call("local_load_f32", "ffPPP", qx, qy, start, end, out);
        return out;
    }
    /** projected load in consistent caller units.
     * @param qy qy (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] projectedLoad(double qy, double[] start, double[] end) {
        double[] out = new double[2];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 2, "out");
        Native.call("projected_load", "dPPP", qy, start, end, out);
        return out;
    }
    /** projected load f32 in consistent caller units.
     * @param qy qy (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] projectedLoad(float qy, float[] start, float[] end) {
        float[] out = new float[2];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 2, "out");
        Native.call("projected_load_f32", "fPPP", qy, start, end, out);
        return out;
    }
    /** fef uniform in consistent caller units.
     * @param w w (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] fefUniform(double w, double l) {
        double[] out = new double[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_uniform", "ddP", w, l, out);
        return out;
    }
    /** fef uniform f32 in consistent caller units.
     * @param w w (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] fefUniform(float w, float l) {
        float[] out = new float[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_uniform_f32", "ffP", w, l, out);
        return out;
    }
    /** fef partial uniform in consistent caller units.
     * @param w w (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param b b (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] fefPartialUniform(double w, double a, double b, double l) {
        double[] out = new double[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_partial_uniform", "ddddP", w, a, b, l, out);
        return out;
    }
    /** fef partial uniform f32 in consistent caller units.
     * @param w w (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param b b (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] fefPartialUniform(float w, float a, float b, float l) {
        float[] out = new float[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_partial_uniform_f32", "ffffP", w, a, b, l, out);
        return out;
    }
    /** fef point in consistent caller units.
     * @param p p (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] fefPoint(double p, double a, double l) {
        double[] out = new double[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_point", "dddP", p, a, l, out);
        return out;
    }
    /** fef point f32 in consistent caller units.
     * @param p p (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] fefPoint(float p, float a, float l) {
        float[] out = new float[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_point_f32", "fffP", p, a, l, out);
        return out;
    }
    /** fef couple in consistent caller units.
     * @param m m (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] fefCouple(double m, double a, double l) {
        double[] out = new double[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_couple", "dddP", m, a, l, out);
        return out;
    }
    /** fef couple f32 in consistent caller units.
     * @param m m (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] fefCouple(float m, float a, float l) {
        float[] out = new float[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_couple_f32", "fffP", m, a, l, out);
        return out;
    }
    /** fef linear in consistent caller units.
     * @param w1 w1 (arrays use C row-major order; lengths are counts)
     * @param w2 w2 (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param b b (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] fefLinear(double w1, double w2, double a, double b, double l) {
        double[] out = new double[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_linear", "dddddP", w1, w2, a, b, l, out);
        return out;
    }
    /** fef linear f32 in consistent caller units.
     * @param w1 w1 (arrays use C row-major order; lengths are counts)
     * @param w2 w2 (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param b b (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] fefLinear(float w1, float w2, float a, float b, float l) {
        float[] out = new float[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_linear_f32", "fffffP", w1, w2, a, b, l, out);
        return out;
    }
    /** fef axial uniform in consistent caller units.
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] fefAxialUniform(double n, double l) {
        double[] out = new double[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_axial_uniform", "ddP", n, l, out);
        return out;
    }
    /** fef axial uniform f32 in consistent caller units.
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] fefAxialUniform(float n, float l) {
        float[] out = new float[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_axial_uniform_f32", "ffP", n, l, out);
        return out;
    }
    /** fef axial point in consistent caller units.
     * @param p p (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] fefAxialPoint(double p, double a, double l) {
        double[] out = new double[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_axial_point", "dddP", p, a, l, out);
        return out;
    }
    /** fef axial point f32 in consistent caller units.
     * @param p p (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] fefAxialPoint(float p, float a, float l) {
        float[] out = new float[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_axial_point_f32", "fffP", p, a, l, out);
        return out;
    }
    /** fef thermal in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param alpha alpha (arrays use C row-major order; lengths are counts)
     * @param dt dt (arrays use C row-major order; lengths are counts)
     * @param dtGrad dtGrad (arrays use C row-major order; lengths are counts)
     * @param depth depth (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] fefThermal(double e, double a, double i, double alpha, double dt, double dtGrad, double depth) {
        double[] out = new double[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_thermal", "dddddddP", e, a, i, alpha, dt, dtGrad, depth, out);
        return out;
    }
    /** fef thermal f32 in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param alpha alpha (arrays use C row-major order; lengths are counts)
     * @param dt dt (arrays use C row-major order; lengths are counts)
     * @param dtGrad dtGrad (arrays use C row-major order; lengths are counts)
     * @param depth depth (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] fefThermal(float e, float a, float i, float alpha, float dt, float dtGrad, float depth) {
        float[] out = new float[6];
        Native.requireLength(out, 6, "out");
        Native.call("fef_thermal_f32", "fffffffP", e, a, i, alpha, dt, dtGrad, depth, out);
        return out;
    }
    /** section forces in consistent caller units.
     * @param q q (arrays use C row-major order; lengths are counts)
     * @param w w (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] sectionForces(double[] q, double w, double n, double l, double x) {
        double[] out = new double[3];
        Native.requireLength(q, 6, "q");
        Native.requireLength(out, 3, "out");
        Native.call("section_forces", "PddddP", q, w, n, l, x, out);
        return out;
    }
    /** section forces f32 in consistent caller units.
     * @param q q (arrays use C row-major order; lengths are counts)
     * @param w w (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] sectionForces(float[] q, float w, float n, float l, float x) {
        float[] out = new float[3];
        Native.requireLength(q, 6, "q");
        Native.requireLength(out, 3, "out");
        Native.call("section_forces_f32", "PffffP", q, w, n, l, x, out);
        return out;
    }
    /** section deflection in consistent caller units.
     * @param d d (arrays use C row-major order; lengths are counts)
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param w w (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] sectionDeflection(double[] d, double e, double i, double w, double l, double x) {
        double[] out = new double[2];
        Native.requireLength(d, 6, "d");
        Native.requireLength(out, 2, "out");
        Native.call("section_deflection", "PdddddP", d, e, i, w, l, x, out);
        return out;
    }
    /** section deflection f32 in consistent caller units.
     * @param d d (arrays use C row-major order; lengths are counts)
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param w w (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] sectionDeflection(float[] d, float e, float i, float w, float l, float x) {
        float[] out = new float[2];
        Native.requireLength(d, 6, "d");
        Native.requireLength(out, 2, "out");
        Native.call("section_deflection_f32", "PfffffP", d, e, i, w, l, x, out);
        return out;
    }
    /** section forces point in consistent caller units.
     * @param q q (arrays use C row-major order; lengths are counts)
     * @param p p (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] sectionForcesPoint(double[] q, double p, double a, double l, double x) {
        double[] out = new double[3];
        Native.requireLength(q, 6, "q");
        Native.requireLength(out, 3, "out");
        Native.call("section_forces_point", "PddddP", q, p, a, l, x, out);
        return out;
    }
    /** section forces point f32 in consistent caller units.
     * @param q q (arrays use C row-major order; lengths are counts)
     * @param p p (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] sectionForcesPoint(float[] q, float p, float a, float l, float x) {
        float[] out = new float[3];
        Native.requireLength(q, 6, "q");
        Native.requireLength(out, 3, "out");
        Native.call("section_forces_point_f32", "PffffP", q, p, a, l, x, out);
        return out;
    }
    /** section forces linear in consistent caller units.
     * @param q q (arrays use C row-major order; lengths are counts)
     * @param w1 w1 (arrays use C row-major order; lengths are counts)
     * @param w2 w2 (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param b b (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] sectionForcesLinear(double[] q, double w1, double w2, double a, double b, double l, double x) {
        double[] out = new double[3];
        Native.requireLength(q, 6, "q");
        Native.requireLength(out, 3, "out");
        Native.call("section_forces_linear", "PddddddP", q, w1, w2, a, b, l, x, out);
        return out;
    }
    /** section forces linear f32 in consistent caller units.
     * @param q q (arrays use C row-major order; lengths are counts)
     * @param w1 w1 (arrays use C row-major order; lengths are counts)
     * @param w2 w2 (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param b b (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] sectionForcesLinear(float[] q, float w1, float w2, float a, float b, float l, float x) {
        float[] out = new float[3];
        Native.requireLength(q, 6, "q");
        Native.requireLength(out, 3, "out");
        Native.call("section_forces_linear_f32", "PffffffP", q, w1, w2, a, b, l, x, out);
        return out;
    }
    /** section forces couple in consistent caller units.
     * @param q q (arrays use C row-major order; lengths are counts)
     * @param m m (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] sectionForcesCouple(double[] q, double m, double a, double l, double x) {
        double[] out = new double[3];
        Native.requireLength(q, 6, "q");
        Native.requireLength(out, 3, "out");
        Native.call("section_forces_couple", "PddddP", q, m, a, l, x, out);
        return out;
    }
    /** section forces couple f32 in consistent caller units.
     * @param q q (arrays use C row-major order; lengths are counts)
     * @param m m (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] sectionForcesCouple(float[] q, float m, float a, float l, float x) {
        float[] out = new float[3];
        Native.requireLength(q, 6, "q");
        Native.requireLength(out, 3, "out");
        Native.call("section_forces_couple_f32", "PffffP", q, m, a, l, x, out);
        return out;
    }
    /** section deflection point in consistent caller units.
     * @param d d (arrays use C row-major order; lengths are counts)
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param p p (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] sectionDeflectionPoint(double[] d, double e, double i, double p, double a, double l, double x) {
        double[] out = new double[2];
        Native.requireLength(d, 6, "d");
        Native.requireLength(out, 2, "out");
        Native.call("section_deflection_point", "PddddddP", d, e, i, p, a, l, x, out);
        return out;
    }
    /** section deflection point f32 in consistent caller units.
     * @param d d (arrays use C row-major order; lengths are counts)
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param p p (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] sectionDeflectionPoint(float[] d, float e, float i, float p, float a, float l, float x) {
        float[] out = new float[2];
        Native.requireLength(d, 6, "d");
        Native.requireLength(out, 2, "out");
        Native.call("section_deflection_point_f32", "PffffffP", d, e, i, p, a, l, x, out);
        return out;
    }
    /** section deflection couple in consistent caller units.
     * @param d d (arrays use C row-major order; lengths are counts)
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param m m (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] sectionDeflectionCouple(double[] d, double e, double i, double m, double a, double l, double x) {
        double[] out = new double[2];
        Native.requireLength(d, 6, "d");
        Native.requireLength(out, 2, "out");
        Native.call("section_deflection_couple", "PddddddP", d, e, i, m, a, l, x, out);
        return out;
    }
    /** section deflection couple f32 in consistent caller units.
     * @param d d (arrays use C row-major order; lengths are counts)
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param m m (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] sectionDeflectionCouple(float[] d, float e, float i, float m, float a, float l, float x) {
        float[] out = new float[2];
        Native.requireLength(d, 6, "d");
        Native.requireLength(out, 2, "out");
        Native.call("section_deflection_couple_f32", "PffffffP", d, e, i, m, a, l, x, out);
        return out;
    }
    /** section deflection linear in consistent caller units.
     * @param d d (arrays use C row-major order; lengths are counts)
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param load load (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] sectionDeflectionLinear(double[] d, double e, double i, double[] load, double l, double x) {
        double[] out = new double[2];
        Native.requireLength(d, 6, "d");
        Native.requireLength(load, 4, "load");
        Native.requireLength(out, 2, "out");
        Native.call("section_deflection_linear", "PddPddP", d, e, i, load, l, x, out);
        return out;
    }
    /** section deflection linear f32 in consistent caller units.
     * @param d d (arrays use C row-major order; lengths are counts)
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param load load (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param x x (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] sectionDeflectionLinear(float[] d, float e, float i, float[] load, float l, float x) {
        float[] out = new float[2];
        Native.requireLength(d, 6, "d");
        Native.requireLength(load, 4, "load");
        Native.requireLength(out, 2, "out");
        Native.call("section_deflection_linear_f32", "PffPffP", d, e, i, load, l, x, out);
        return out;
    }
    /** ldlt solve in consistent caller units.
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param aLen aLen (arrays use C row-major order; lengths are counts)
     * @param b b (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void ldltSolve(double[] a, long aLen, double[] b, long n) {
        Native.requireLength(a, aLen, "a");
        Native.requireCount(aLen, "a_len");
        Native.requireLength(b, n, "b");
        Native.requireCount(n, "n");
        Native.call("ldlt_solve", "PzPz", a, aLen, b, n);
    }
    /** ldlt solve f32 in consistent caller units.
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param aLen aLen (arrays use C row-major order; lengths are counts)
     * @param b b (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void ldltSolve(float[] a, long aLen, float[] b, long n) {
        Native.requireLength(a, aLen, "a");
        Native.requireCount(aLen, "a_len");
        Native.requireLength(b, n, "b");
        Native.requireCount(n, "n");
        Native.call("ldlt_solve_f32", "PzPz", a, aLen, b, n);
    }
    /** frame3d rotation in consistent caller units.
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @param up up (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] frame3dRotation(double[] start, double[] end, double[] up) {
        double[] out = new double[9];
        Native.requireLength(start, 3, "start");
        Native.requireLength(end, 3, "end");
        Native.requireLength(up, 3, "up");
        Native.requireLength(out, 9, "out");
        Native.call("frame3d_rotation", "PPPP", start, end, up, out);
        return out;
    }
    /** frame3d local stiffness in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param g g (arrays use C row-major order; lengths are counts)
     * @param area area (arrays use C row-major order; lengths are counts)
     * @param iy iy (arrays use C row-major order; lengths are counts)
     * @param iz iz (arrays use C row-major order; lengths are counts)
     * @param j j (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] frame3dLocalStiffness(double e, double g, double area, double iy, double iz, double j, double l) {
        double[] out = new double[144];
        Native.requireLength(out, 144, "out");
        Native.call("frame3d_local_stiffness", "dddddddP", e, g, area, iy, iz, j, l, out);
        return out;
    }
    /** frame3d global stiffness in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param g g (arrays use C row-major order; lengths are counts)
     * @param area area (arrays use C row-major order; lengths are counts)
     * @param iy iy (arrays use C row-major order; lengths are counts)
     * @param iz iz (arrays use C row-major order; lengths are counts)
     * @param j j (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @param up up (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] frame3dGlobalStiffness(double e, double g, double area, double iy, double iz, double j, double[] start, double[] end, double[] up) {
        double[] out = new double[144];
        Native.requireLength(start, 3, "start");
        Native.requireLength(end, 3, "end");
        Native.requireLength(up, 3, "up");
        Native.requireLength(out, 144, "out");
        Native.call("frame3d_global_stiffness", "ddddddPPPP", e, g, area, iy, iz, j, start, end, up, out);
        return out;
    }
    /** frame3d amplify p delta af in consistent caller units.
     * @param firstOrder firstOrder (arrays use C row-major order; lengths are counts)
     * @param p p (arrays use C row-major order; lengths are counts)
     * @param pCr pCr (arrays use C row-major order; lengths are counts)
     * @return output value
     * @throws FrameException if the C library rejects the input
     */
    public static double frame3dAmplifyPDeltaAf(double firstOrder, double p, double pCr) {
        double[] out = new double[1];
        Native.call("frame3d_amplify_p_delta_af", "dddP", firstOrder, p, pCr, out);
        return out[0];
    }
    /** frame3d combine in consistent caller units.
     * @param cases cases (arrays use C row-major order; lengths are counts)
     * @param factors factors (arrays use C row-major order; lengths are counts)
     * @param count count (arrays use C row-major order; lengths are counts)
     * @param len len (arrays use C row-major order; lengths are counts)
     * @param out out (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frame3dCombine(double[] cases, double[] factors, long count, long len, double[] out) {
        Native.requireLength(cases, Math.multiplyExact(count, len), "cases");
        Native.requireLength(factors, count, "factors");
        Native.requireCount(count, "count");
        Native.requireCount(len, "len");
        Native.requireLength(out, len, "out");
        Native.call("frame3d_combine", "PPzzP", cases, factors, count, len, out);
    }
    /** frame3d rotation f32 in consistent caller units.
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @param up up (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] frame3dRotation(float[] start, float[] end, float[] up) {
        float[] out = new float[9];
        Native.requireLength(start, 3, "start");
        Native.requireLength(end, 3, "end");
        Native.requireLength(up, 3, "up");
        Native.requireLength(out, 9, "out");
        Native.call("frame3d_rotation_f32", "PPPP", start, end, up, out);
        return out;
    }
    /** frame3d local stiffness f32 in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param g g (arrays use C row-major order; lengths are counts)
     * @param area area (arrays use C row-major order; lengths are counts)
     * @param iy iy (arrays use C row-major order; lengths are counts)
     * @param iz iz (arrays use C row-major order; lengths are counts)
     * @param j j (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] frame3dLocalStiffness(float e, float g, float area, float iy, float iz, float j, float l) {
        float[] out = new float[144];
        Native.requireLength(out, 144, "out");
        Native.call("frame3d_local_stiffness_f32", "fffffffP", e, g, area, iy, iz, j, l, out);
        return out;
    }
    /** frame3d global stiffness f32 in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param g g (arrays use C row-major order; lengths are counts)
     * @param area area (arrays use C row-major order; lengths are counts)
     * @param iy iy (arrays use C row-major order; lengths are counts)
     * @param iz iz (arrays use C row-major order; lengths are counts)
     * @param j j (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @param up up (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] frame3dGlobalStiffness(float e, float g, float area, float iy, float iz, float j, float[] start, float[] end, float[] up) {
        float[] out = new float[144];
        Native.requireLength(start, 3, "start");
        Native.requireLength(end, 3, "end");
        Native.requireLength(up, 3, "up");
        Native.requireLength(out, 144, "out");
        Native.call("frame3d_global_stiffness_f32", "ffffffPPPP", e, g, area, iy, iz, j, start, end, up, out);
        return out;
    }
    /** frame3d amplify p delta af f32 in consistent caller units.
     * @param firstOrder firstOrder (arrays use C row-major order; lengths are counts)
     * @param p p (arrays use C row-major order; lengths are counts)
     * @param pCr pCr (arrays use C row-major order; lengths are counts)
     * @return output value
     * @throws FrameException if the C library rejects the input
     */
    public static float frame3dAmplifyPDeltaAf(float firstOrder, float p, float pCr) {
        float[] out = new float[1];
        Native.call("frame3d_amplify_p_delta_af_f32", "fffP", firstOrder, p, pCr, out);
        return out[0];
    }
    /** frame3d combine f32 in consistent caller units.
     * @param cases cases (arrays use C row-major order; lengths are counts)
     * @param factors factors (arrays use C row-major order; lengths are counts)
     * @param count count (arrays use C row-major order; lengths are counts)
     * @param len len (arrays use C row-major order; lengths are counts)
     * @param out out (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frame3dCombine(float[] cases, float[] factors, long count, long len, float[] out) {
        Native.requireLength(cases, Math.multiplyExact(count, len), "cases");
        Native.requireLength(factors, count, "factors");
        Native.requireCount(count, "count");
        Native.requireCount(len, "len");
        Native.requireLength(out, len, "out");
        Native.call("frame3d_combine_f32", "PPzzP", cases, factors, count, len, out);
    }
    /** inclined rotation in consistent caller units.
     * @param cos cos (arrays use C row-major order; lengths are counts)
     * @param sin sin (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] inclinedRotation(double cos, double sin) {
        double[] out = new double[9];
        Native.requireLength(out, 9, "out");
        Native.call("inclined_rotation", "ddP", cos, sin, out);
        return out;
    }
    /** inclined restrain in consistent caller units.
     * @param k k (arrays use C row-major order; lengths are counts)
     * @param kLen kLen (arrays use C row-major order; lengths are counts)
     * @param f f (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param node node (arrays use C row-major order; lengths are counts)
     * @param cos cos (arrays use C row-major order; lengths are counts)
     * @param sin sin (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void inclinedRestrain(double[] k, long kLen, double[] f, long n, long node, double cos, double sin) {
        Native.requireLength(k, kLen, "k");
        Native.requireCount(kLen, "k_len");
        Native.requireLength(f, n, "f");
        Native.requireCount(n, "n");
        Native.requireCount(node, "node");
        Native.call("inclined_restrain", "PzPzzdd", k, kLen, f, n, node, cos, sin);
    }
    /** inclined restore in consistent caller units.
     * @param v v (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param node node (arrays use C row-major order; lengths are counts)
     * @param cos cos (arrays use C row-major order; lengths are counts)
     * @param sin sin (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void inclinedRestore(double[] v, long n, long node, double cos, double sin) {
        Native.requireLength(v, n, "v");
        Native.requireCount(n, "n");
        Native.requireCount(node, "node");
        Native.call("inclined_restore", "Pzzdd", v, n, node, cos, sin);
    }
    /** half bandwidth in consistent caller units.
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param aLen aLen (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @return output value
     * @throws FrameException if the C library rejects the input
     */
    public static long halfBandwidth(double[] a, long aLen, long n) {
        long[] out = new long[1];
        Native.requireLength(a, aLen, "a");
        Native.requireCount(aLen, "a_len");
        Native.requireCount(n, "n");
        Native.call("half_bandwidth", "PzzP", a, aLen, n, out);
        return out[0];
    }
    /** band from dense in consistent caller units.
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param aLen aLen (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param bw bw (arrays use C row-major order; lengths are counts)
     * @param band band (arrays use C row-major order; lengths are counts)
     * @param bandLen bandLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void bandFromDense(double[] a, long aLen, long n, long bw, double[] band, long bandLen) {
        Native.requireLength(a, aLen, "a");
        Native.requireCount(aLen, "a_len");
        Native.requireCount(n, "n");
        Native.requireCount(bw, "bw");
        Native.requireLength(band, bandLen, "band");
        Native.requireCount(bandLen, "band_len");
        Native.call("band_from_dense", "PzzzPz", a, aLen, n, bw, band, bandLen);
    }
    /** band ldlt solve in consistent caller units.
     * @param band band (arrays use C row-major order; lengths are counts)
     * @param bandLen bandLen (arrays use C row-major order; lengths are counts)
     * @param bw bw (arrays use C row-major order; lengths are counts)
     * @param b b (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void bandLdltSolve(double[] band, long bandLen, long bw, double[] b, long n) {
        Native.requireLength(band, bandLen, "band");
        Native.requireCount(bandLen, "band_len");
        Native.requireCount(bw, "bw");
        Native.requireLength(b, n, "b");
        Native.requireCount(n, "n");
        Native.call("band_ldlt_solve", "PzzPz", band, bandLen, bw, b, n);
    }
    /** inclined rotation f32 in consistent caller units.
     * @param cos cos (arrays use C row-major order; lengths are counts)
     * @param sin sin (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] inclinedRotation(float cos, float sin) {
        float[] out = new float[9];
        Native.requireLength(out, 9, "out");
        Native.call("inclined_rotation_f32", "ffP", cos, sin, out);
        return out;
    }
    /** inclined restrain f32 in consistent caller units.
     * @param k k (arrays use C row-major order; lengths are counts)
     * @param kLen kLen (arrays use C row-major order; lengths are counts)
     * @param f f (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param node node (arrays use C row-major order; lengths are counts)
     * @param cos cos (arrays use C row-major order; lengths are counts)
     * @param sin sin (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void inclinedRestrain(float[] k, long kLen, float[] f, long n, long node, float cos, float sin) {
        Native.requireLength(k, kLen, "k");
        Native.requireCount(kLen, "k_len");
        Native.requireLength(f, n, "f");
        Native.requireCount(n, "n");
        Native.requireCount(node, "node");
        Native.call("inclined_restrain_f32", "PzPzzff", k, kLen, f, n, node, cos, sin);
    }
    /** inclined restore f32 in consistent caller units.
     * @param v v (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param node node (arrays use C row-major order; lengths are counts)
     * @param cos cos (arrays use C row-major order; lengths are counts)
     * @param sin sin (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void inclinedRestore(float[] v, long n, long node, float cos, float sin) {
        Native.requireLength(v, n, "v");
        Native.requireCount(n, "n");
        Native.requireCount(node, "node");
        Native.call("inclined_restore_f32", "Pzzff", v, n, node, cos, sin);
    }
    /** half bandwidth f32 in consistent caller units.
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param aLen aLen (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @return output value
     * @throws FrameException if the C library rejects the input
     */
    public static long halfBandwidth(float[] a, long aLen, long n) {
        long[] out = new long[1];
        Native.requireLength(a, aLen, "a");
        Native.requireCount(aLen, "a_len");
        Native.requireCount(n, "n");
        Native.call("half_bandwidth_f32", "PzzP", a, aLen, n, out);
        return out[0];
    }
    /** band from dense f32 in consistent caller units.
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param aLen aLen (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param bw bw (arrays use C row-major order; lengths are counts)
     * @param band band (arrays use C row-major order; lengths are counts)
     * @param bandLen bandLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void bandFromDense(float[] a, long aLen, long n, long bw, float[] band, long bandLen) {
        Native.requireLength(a, aLen, "a");
        Native.requireCount(aLen, "a_len");
        Native.requireCount(n, "n");
        Native.requireCount(bw, "bw");
        Native.requireLength(band, bandLen, "band");
        Native.requireCount(bandLen, "band_len");
        Native.call("band_from_dense_f32", "PzzzPz", a, aLen, n, bw, band, bandLen);
    }
    /** band ldlt solve f32 in consistent caller units.
     * @param band band (arrays use C row-major order; lengths are counts)
     * @param bandLen bandLen (arrays use C row-major order; lengths are counts)
     * @param bw bw (arrays use C row-major order; lengths are counts)
     * @param b b (arrays use C row-major order; lengths are counts)
     * @param n n (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void bandLdltSolve(float[] band, long bandLen, long bw, float[] b, long n) {
        Native.requireLength(band, bandLen, "band");
        Native.requireCount(bandLen, "band_len");
        Native.requireCount(bw, "bw");
        Native.requireLength(b, n, "b");
        Native.requireCount(n, "n");
        Native.call("band_ldlt_solve_f32", "PzzPz", band, bandLen, bw, b, n);
    }
    /** work len in consistent caller units.
     * @param n n (arrays use C row-major order; lengths are counts)
     * @return output value
     * @throws FrameException if the C library rejects the input
     */
    public static long workLen(long n) {
        long[] out = new long[1];
        Native.requireCount(n, "n");
        Native.call("work_len", "zP", n, out);
        return out[0];
    }
    /** frame local geometric stiffness in consistent caller units.
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] frameLocalGeometricStiffness(double n, double l) {
        double[] out = new double[36];
        Native.requireLength(out, 36, "out");
        Native.call("frame_local_geometric_stiffness", "ddP", n, l, out);
        return out;
    }
    /** frame local geometric stiffness f32 in consistent caller units.
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] frameLocalGeometricStiffness(float n, float l) {
        float[] out = new float[36];
        Native.requireLength(out, 36, "out");
        Native.call("frame_local_geometric_stiffness_f32", "ffP", n, l, out);
        return out;
    }
    /** frame global geometric stiffness in consistent caller units.
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] frameGlobalGeometricStiffness(double n, double[] start, double[] end) {
        double[] out = new double[36];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 36, "out");
        Native.call("frame_global_geometric_stiffness", "dPPP", n, start, end, out);
        return out;
    }
    /** frame global geometric stiffness f32 in consistent caller units.
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] frameGlobalGeometricStiffness(float n, float[] start, float[] end) {
        float[] out = new float[36];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 36, "out");
        Native.call("frame_global_geometric_stiffness_f32", "fPPP", n, start, end, out);
        return out;
    }
    /** timoshenko local stiffness in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param g g (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param aShear aShear (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] timoshenkoLocalStiffness(double e, double g, double a, double aShear, double i, double l) {
        double[] out = new double[36];
        Native.requireLength(out, 36, "out");
        Native.call("timoshenko_local_stiffness", "ddddddP", e, g, a, aShear, i, l, out);
        return out;
    }
    /** timoshenko local stiffness f32 in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param g g (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param aShear aShear (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] timoshenkoLocalStiffness(float e, float g, float a, float aShear, float i, float l) {
        float[] out = new float[36];
        Native.requireLength(out, 36, "out");
        Native.call("timoshenko_local_stiffness_f32", "ffffffP", e, g, a, aShear, i, l, out);
        return out;
    }
    /** timoshenko global stiffness in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param g g (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param aShear aShear (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] timoshenkoGlobalStiffness(double e, double g, double a, double aShear, double i, double[] start, double[] end) {
        double[] out = new double[36];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 36, "out");
        Native.call("timoshenko_global_stiffness", "dddddPPP", e, g, a, aShear, i, start, end, out);
        return out;
    }
    /** timoshenko global stiffness f32 in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param g g (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param aShear aShear (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param start start (arrays use C row-major order; lengths are counts)
     * @param end end (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] timoshenkoGlobalStiffness(float e, float g, float a, float aShear, float i, float[] start, float[] end) {
        float[] out = new float[36];
        Native.requireLength(start, 2, "start");
        Native.requireLength(end, 2, "end");
        Native.requireLength(out, 36, "out");
        Native.call("timoshenko_global_stiffness_f32", "fffffPPP", e, g, a, aShear, i, start, end, out);
        return out;
    }
    /** spring local stiffness in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param k1 k1 (arrays use C row-major order; lengths are counts)
     * @param k2 k2 (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] springLocalStiffness(double e, double a, double i, double l, double k1, double k2) {
        double[] out = new double[36];
        Native.requireLength(out, 36, "out");
        Native.call("spring_local_stiffness", "ddddddP", e, a, i, l, k1, k2, out);
        return out;
    }
    /** spring local stiffness f32 in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param a a (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param k1 k1 (arrays use C row-major order; lengths are counts)
     * @param k2 k2 (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] springLocalStiffness(float e, float a, float i, float l, float k1, float k2) {
        float[] out = new float[36];
        Native.requireLength(out, 36, "out");
        Native.call("spring_local_stiffness_f32", "ffffffP", e, a, i, l, k1, k2, out);
        return out;
    }
    /** spring fixed end in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param k1 k1 (arrays use C row-major order; lengths are counts)
     * @param k2 k2 (arrays use C row-major order; lengths are counts)
     * @param fef fef (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static double[] springFixedEnd(double e, double i, double l, double k1, double k2, double[] fef) {
        double[] out = new double[6];
        Native.requireLength(fef, 6, "fef");
        Native.requireLength(out, 6, "out");
        Native.call("spring_fixed_end", "dddddPP", e, i, l, k1, k2, fef, out);
        return out;
    }
    /** spring fixed end f32 in consistent caller units.
     * @param e e (arrays use C row-major order; lengths are counts)
     * @param i i (arrays use C row-major order; lengths are counts)
     * @param l l (arrays use C row-major order; lengths are counts)
     * @param k1 k1 (arrays use C row-major order; lengths are counts)
     * @param k2 k2 (arrays use C row-major order; lengths are counts)
     * @param fef fef (arrays use C row-major order; lengths are counts)
     * @return output values
     * @throws FrameException if the C library rejects the input
     */
    public static float[] springFixedEnd(float e, float i, float l, float k1, float k2, float[] fef) {
        float[] out = new float[6];
        Native.requireLength(fef, 6, "fef");
        Native.requireLength(out, 6, "out");
        Native.call("spring_fixed_end_f32", "fffffPP", e, i, l, k1, k2, fef, out);
        return out;
    }
    /** check slices in consistent caller units.
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @return output value
     * @throws FrameException if the C library rejects the input
     */
    public static long checkSlices(long n, long work, long disp, long react) {
        long[] out = new long[1];
        Native.requireCount(n, "n");
        Native.requireCount(work, "work");
        Native.requireCount(disp, "disp");
        Native.requireCount(react, "react");
        Native.call("check_slices", "zzzzP", n, work, disp, react, out);
        return out[0];
    }
    /** check slices f32 in consistent caller units.
     * @param n n (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @return output value
     * @throws FrameException if the C library rejects the input
     */
    public static long checkSlicesF32(long n, long work, long disp, long react) {
        long[] out = new long[1];
        Native.requireCount(n, "n");
        Native.requireCount(work, "work");
        Native.requireCount(disp, "disp");
        Native.requireCount(react, "react");
        Native.call("check_slices_f32", "zzzzP", n, work, disp, react, out);
        return out[0];
    }
    /** truss check in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void trussCheck(Truss model) {
        Native.call("truss_check", "P", model);
    }
    /** frame check in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frameCheck(FrameModel model) {
        Native.call("frame_check", "P", model);
    }
    /** truss solve in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void trussSolve(Truss model, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen) {
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.call("truss_solve", "PPzPzPz", model, work, workLen, disp, dispLen, react, reactLen);
    }
    /** bar forces in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param out out (arrays use C row-major order; lengths are counts)
     * @param outLen outLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void barForces(Truss model, double[] disp, long dispLen, double[] out, long outLen) {
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(out, outLen, "out");
        Native.requireCount(outLen, "out_len");
        Native.call("bar_forces", "PPzPz", model, disp, dispLen, out, outLen);
    }
    /** frame solve in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frameSolve(FrameModel model, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen) {
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.call("frame_solve", "PPzPzPz", model, work, workLen, disp, dispLen, react, reactLen);
    }
    /** member end forces in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param out out (arrays use C row-major order; lengths are counts)
     * @param outLen outLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void memberEndForces(FrameModel model, double[] disp, long dispLen, double[] out, long outLen) {
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(out, Math.multiplyExact(outLen, 6L), "out");
        Native.requireCount(outLen, "out_len");
        Native.call("member_end_forces", "PPzPz", model, disp, dispLen, out, outLen);
    }
    /** frame solve with axial in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param axial axial (arrays use C row-major order; lengths are counts)
     * @param axialLen axialLen (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frameSolveWithAxial(FrameModel model, double[] axial, long axialLen, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen) {
        Native.requireLength(axial, axialLen, "axial");
        Native.requireCount(axialLen, "axial_len");
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.call("frame_solve_with_axial", "PPzPzPzPz", model, axial, axialLen, work, workLen, disp, dispLen, react, reactLen);
    }
    /** frame solve prescribed in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param prescribed prescribed (arrays use C row-major order; lengths are counts)
     * @param prescribedLen prescribedLen (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frameSolvePrescribed(FrameModel model, double[] prescribed, long prescribedLen, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen) {
        Native.requireLength(prescribed, prescribedLen, "prescribed");
        Native.requireCount(prescribedLen, "prescribed_len");
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.call("frame_solve_prescribed", "PPzPzPzPz", model, prescribed, prescribedLen, work, workLen, disp, dispLen, react, reactLen);
    }
    /** truss solve imposed in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param strain strain (arrays use C row-major order; lengths are counts)
     * @param strainLen strainLen (arrays use C row-major order; lengths are counts)
     * @param prescribed prescribed (arrays use C row-major order; lengths are counts)
     * @param prescribedLen prescribedLen (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void trussSolveImposed(Truss model, double[] strain, long strainLen, double[] prescribed, long prescribedLen, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen) {
        Native.requireLength(strain, strainLen, "strain");
        Native.requireCount(strainLen, "strain_len");
        Native.requireLength(prescribed, prescribedLen, "prescribed");
        Native.requireCount(prescribedLen, "prescribed_len");
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.call("truss_solve_imposed", "PPzPzPzPzPz", model, strain, strainLen, prescribed, prescribedLen, work, workLen, disp, dispLen, react, reactLen);
    }
    /** bar forces imposed in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param strain strain (arrays use C row-major order; lengths are counts)
     * @param strainLen strainLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param out out (arrays use C row-major order; lengths are counts)
     * @param outLen outLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void barForcesImposed(Truss model, double[] strain, long strainLen, double[] disp, long dispLen, double[] out, long outLen) {
        Native.requireLength(strain, strainLen, "strain");
        Native.requireCount(strainLen, "strain_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(out, outLen, "out");
        Native.requireCount(outLen, "out_len");
        Native.call("bar_forces_imposed", "PPzPzPz", model, strain, strainLen, disp, dispLen, out, outLen);
    }
    /** truss check f32 in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void trussCheck(TrussF32 model) {
        Native.call("truss_check_f32", "P", model);
    }
    /** frame check f32 in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frameCheck(FrameF32 model) {
        Native.call("frame_check_f32", "P", model);
    }
    /** truss solve f32 in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void trussSolve(TrussF32 model, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen) {
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.call("truss_solve_f32", "PPzPzPz", model, work, workLen, disp, dispLen, react, reactLen);
    }
    /** bar forces f32 in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param out out (arrays use C row-major order; lengths are counts)
     * @param outLen outLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void barForces(TrussF32 model, float[] disp, long dispLen, float[] out, long outLen) {
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(out, outLen, "out");
        Native.requireCount(outLen, "out_len");
        Native.call("bar_forces_f32", "PPzPz", model, disp, dispLen, out, outLen);
    }
    /** frame solve f32 in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frameSolve(FrameF32 model, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen) {
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.call("frame_solve_f32", "PPzPzPz", model, work, workLen, disp, dispLen, react, reactLen);
    }
    /** member end forces f32 in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param out out (arrays use C row-major order; lengths are counts)
     * @param outLen outLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void memberEndForces(FrameF32 model, float[] disp, long dispLen, float[] out, long outLen) {
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(out, Math.multiplyExact(outLen, 6L), "out");
        Native.requireCount(outLen, "out_len");
        Native.call("member_end_forces_f32", "PPzPz", model, disp, dispLen, out, outLen);
    }
    /** frame solve with axial f32 in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param axial axial (arrays use C row-major order; lengths are counts)
     * @param axialLen axialLen (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frameSolveWithAxial(FrameF32 model, float[] axial, long axialLen, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen) {
        Native.requireLength(axial, axialLen, "axial");
        Native.requireCount(axialLen, "axial_len");
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.call("frame_solve_with_axial_f32", "PPzPzPzPz", model, axial, axialLen, work, workLen, disp, dispLen, react, reactLen);
    }
    /** frame solve prescribed f32 in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param prescribed prescribed (arrays use C row-major order; lengths are counts)
     * @param prescribedLen prescribedLen (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frameSolvePrescribed(FrameF32 model, float[] prescribed, long prescribedLen, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen) {
        Native.requireLength(prescribed, prescribedLen, "prescribed");
        Native.requireCount(prescribedLen, "prescribed_len");
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.call("frame_solve_prescribed_f32", "PPzPzPzPz", model, prescribed, prescribedLen, work, workLen, disp, dispLen, react, reactLen);
    }
    /** truss solve imposed f32 in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param strain strain (arrays use C row-major order; lengths are counts)
     * @param strainLen strainLen (arrays use C row-major order; lengths are counts)
     * @param prescribed prescribed (arrays use C row-major order; lengths are counts)
     * @param prescribedLen prescribedLen (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void trussSolveImposed(TrussF32 model, float[] strain, long strainLen, float[] prescribed, long prescribedLen, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen) {
        Native.requireLength(strain, strainLen, "strain");
        Native.requireCount(strainLen, "strain_len");
        Native.requireLength(prescribed, prescribedLen, "prescribed");
        Native.requireCount(prescribedLen, "prescribed_len");
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.call("truss_solve_imposed_f32", "PPzPzPzPzPz", model, strain, strainLen, prescribed, prescribedLen, work, workLen, disp, dispLen, react, reactLen);
    }
    /** bar forces imposed f32 in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param strain strain (arrays use C row-major order; lengths are counts)
     * @param strainLen strainLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param out out (arrays use C row-major order; lengths are counts)
     * @param outLen outLen (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void barForcesImposed(TrussF32 model, float[] strain, long strainLen, float[] disp, long dispLen, float[] out, long outLen) {
        Native.requireLength(strain, strainLen, "strain");
        Native.requireCount(strainLen, "strain_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(out, outLen, "out");
        Native.requireCount(outLen, "out_len");
        Native.call("bar_forces_imposed_f32", "PPzPzPz", model, strain, strainLen, disp, dispLen, out, outLen);
    }
    /** frame solve p delta in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param maxIter maxIter (arrays use C row-major order; lengths are counts)
     * @param tol tol (arrays use C row-major order; lengths are counts)
     * @param axial axial (arrays use C row-major order; lengths are counts)
     * @param axialLen axialLen (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @param iterations iterations (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frameSolvePDelta(FrameModel model, long maxIter, double tol, double[] axial, long axialLen, double[] work, long workLen, double[] disp, long dispLen, double[] react, long reactLen, long[] iterations) {
        Native.requireCount(maxIter, "max_iter");
        Native.requireLength(axial, axialLen, "axial");
        Native.requireCount(axialLen, "axial_len");
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.requireLength(iterations, 1, "iterations");
        Native.call("frame_solve_p_delta", "PzdPzPzPzPzP", model, maxIter, tol, axial, axialLen, work, workLen, disp, dispLen, react, reactLen, iterations);
    }
    /** frame solve p delta f32 in consistent caller units.
     * @param model model (arrays use C row-major order; lengths are counts)
     * @param maxIter maxIter (arrays use C row-major order; lengths are counts)
     * @param tol tol (arrays use C row-major order; lengths are counts)
     * @param axial axial (arrays use C row-major order; lengths are counts)
     * @param axialLen axialLen (arrays use C row-major order; lengths are counts)
     * @param work work (arrays use C row-major order; lengths are counts)
     * @param workLen workLen (arrays use C row-major order; lengths are counts)
     * @param disp disp (arrays use C row-major order; lengths are counts)
     * @param dispLen dispLen (arrays use C row-major order; lengths are counts)
     * @param react react (arrays use C row-major order; lengths are counts)
     * @param reactLen reactLen (arrays use C row-major order; lengths are counts)
     * @param iterations iterations (arrays use C row-major order; lengths are counts)
     * @throws FrameException if the C library rejects the input
     */
    public static void frameSolvePDelta(FrameF32 model, long maxIter, float tol, float[] axial, long axialLen, float[] work, long workLen, float[] disp, long dispLen, float[] react, long reactLen, long[] iterations) {
        Native.requireCount(maxIter, "max_iter");
        Native.requireLength(axial, axialLen, "axial");
        Native.requireCount(axialLen, "axial_len");
        Native.requireLength(work, workLen, "work");
        Native.requireCount(workLen, "work_len");
        Native.requireLength(disp, dispLen, "disp");
        Native.requireCount(dispLen, "disp_len");
        Native.requireLength(react, reactLen, "react");
        Native.requireCount(reactLen, "react_len");
        Native.requireLength(iterations, 1, "iterations");
        Native.call("frame_solve_p_delta_f32", "PzfPzPzPzPzP", model, maxIter, tol, axial, axialLen, work, workLen, disp, dispLen, react, reactLen, iterations);
    }
    // BEGIN GENERATED UNCERTAIN (python3 -I tools/gen_java_uncertain.py)
    /** frame local stiffness with measured inputs (the plain call is above).
     * @param e measured input e, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @return 36 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frameLocalStiffness(Measured e, Measured a, Measured i, Measured l) {
        return Uncertainty.run("frame_local_stiffness", new String[] {"e", "a", "i", "l"}, 36,
            new Measured[] {e, a, i, l}, -1);
    }
    /** frame local stiffness with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 36 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frameLocalStiffnessPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("frame_local_stiffness", new String[] {"e", "a", "i", "l"}, 36,
            value, stdDev, corr, -1);
    }
    /** frame local geometric stiffness with measured inputs (the plain call is above).
     * @param n measured input n, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @return 36 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frameLocalGeometricStiffness(Measured n, Measured l) {
        return Uncertainty.run("frame_local_geometric_stiffness", new String[] {"n", "l"}, 36,
            new Measured[] {n, l}, -1);
    }
    /** frame local geometric stiffness with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 36 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frameLocalGeometricStiffnessPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("frame_local_geometric_stiffness", new String[] {"n", "l"}, 36,
            value, stdDev, corr, -1);
    }
    /** released local stiffness with measured inputs (the plain call is above).
     * @param e measured input e, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @param release release code, exact, as in the plain call
     * @return 36 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] releasedLocalStiffness(Measured e, Measured a, Measured i, Measured l, int release) {
        return Uncertainty.run("released_local_stiffness", new String[] {"e", "a", "i", "l"}, 36,
            new Measured[] {e, a, i, l}, release);
    }
    /** released local stiffness with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @param release release code, exact, as in the plain call
     * @return 36 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] releasedLocalStiffnessPropagate(double[] value, double[] stdDev,
                                              double[] corr, int release) {
        return Uncertainty.propagate("released_local_stiffness", new String[] {"e", "a", "i", "l"}, 36,
            value, stdDev, corr, release);
    }
    /** timoshenko local stiffness with measured inputs (the plain call is above).
     * @param e measured input e, one measured number (value, std_dev)
     * @param g measured input g, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param aShear measured input a_shear, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @return 36 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] timoshenkoLocalStiffness(Measured e, Measured g, Measured a, Measured aShear, Measured i, Measured l) {
        return Uncertainty.run("timoshenko_local_stiffness", new String[] {"e", "g", "a", "a_shear", "i", "l"}, 36,
            new Measured[] {e, g, a, aShear, i, l}, -1);
    }
    /** timoshenko local stiffness with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 36 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] timoshenkoLocalStiffnessPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("timoshenko_local_stiffness", new String[] {"e", "g", "a", "a_shear", "i", "l"}, 36,
            value, stdDev, corr, -1);
    }
    /** spring local stiffness with measured inputs (the plain call is above).
     * @param e measured input e, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @param k1 measured input k1, one measured number (value, std_dev)
     * @param k2 measured input k2, one measured number (value, std_dev)
     * @return 36 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] springLocalStiffness(Measured e, Measured a, Measured i, Measured l, Measured k1, Measured k2) {
        return Uncertainty.run("spring_local_stiffness", new String[] {"e", "a", "i", "l", "k1", "k2"}, 36,
            new Measured[] {e, a, i, l, k1, k2}, -1);
    }
    /** spring local stiffness with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 36 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] springLocalStiffnessPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("spring_local_stiffness", new String[] {"e", "a", "i", "l", "k1", "k2"}, 36,
            value, stdDev, corr, -1);
    }
    /** inclined rotation with measured inputs (the plain call is above).
     * @param cos measured input cos, one measured number (value, std_dev)
     * @param sin measured input sin, one measured number (value, std_dev)
     * @return 9 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] inclinedRotation(Measured cos, Measured sin) {
        return Uncertainty.run("inclined_rotation", new String[] {"cos", "sin"}, 9,
            new Measured[] {cos, sin}, -1);
    }
    /** inclined rotation with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 9 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] inclinedRotationPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("inclined_rotation", new String[] {"cos", "sin"}, 9,
            value, stdDev, corr, -1);
    }
    /** fef uniform with measured inputs (the plain call is above).
     * @param w measured input w, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @return 6 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefUniform(Measured w, Measured l) {
        return Uncertainty.run("fef_uniform", new String[] {"w", "l"}, 6,
            new Measured[] {w, l}, -1);
    }
    /** fef uniform with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 6 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefUniformPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("fef_uniform", new String[] {"w", "l"}, 6,
            value, stdDev, corr, -1);
    }
    /** fef partial uniform with measured inputs (the plain call is above).
     * @param w measured input w, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param b measured input b, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @return 6 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefPartialUniform(Measured w, Measured a, Measured b, Measured l) {
        return Uncertainty.run("fef_partial_uniform", new String[] {"w", "a", "b", "l"}, 6,
            new Measured[] {w, a, b, l}, -1);
    }
    /** fef partial uniform with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 6 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefPartialUniformPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("fef_partial_uniform", new String[] {"w", "a", "b", "l"}, 6,
            value, stdDev, corr, -1);
    }
    /** fef point with measured inputs (the plain call is above).
     * @param p measured input p, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @return 6 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefPoint(Measured p, Measured a, Measured l) {
        return Uncertainty.run("fef_point", new String[] {"p", "a", "l"}, 6,
            new Measured[] {p, a, l}, -1);
    }
    /** fef point with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 6 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefPointPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("fef_point", new String[] {"p", "a", "l"}, 6,
            value, stdDev, corr, -1);
    }
    /** fef couple with measured inputs (the plain call is above).
     * @param m measured input m, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @return 6 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefCouple(Measured m, Measured a, Measured l) {
        return Uncertainty.run("fef_couple", new String[] {"m", "a", "l"}, 6,
            new Measured[] {m, a, l}, -1);
    }
    /** fef couple with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 6 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefCouplePropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("fef_couple", new String[] {"m", "a", "l"}, 6,
            value, stdDev, corr, -1);
    }
    /** fef linear with measured inputs (the plain call is above).
     * @param w1 measured input w1, one measured number (value, std_dev)
     * @param w2 measured input w2, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param b measured input b, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @return 6 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefLinear(Measured w1, Measured w2, Measured a, Measured b, Measured l) {
        return Uncertainty.run("fef_linear", new String[] {"w1", "w2", "a", "b", "l"}, 6,
            new Measured[] {w1, w2, a, b, l}, -1);
    }
    /** fef linear with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 6 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefLinearPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("fef_linear", new String[] {"w1", "w2", "a", "b", "l"}, 6,
            value, stdDev, corr, -1);
    }
    /** fef axial uniform with measured inputs (the plain call is above).
     * @param n measured input n, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @return 6 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefAxialUniform(Measured n, Measured l) {
        return Uncertainty.run("fef_axial_uniform", new String[] {"n", "l"}, 6,
            new Measured[] {n, l}, -1);
    }
    /** fef axial uniform with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 6 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefAxialUniformPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("fef_axial_uniform", new String[] {"n", "l"}, 6,
            value, stdDev, corr, -1);
    }
    /** fef axial point with measured inputs (the plain call is above).
     * @param p measured input p, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @return 6 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefAxialPoint(Measured p, Measured a, Measured l) {
        return Uncertainty.run("fef_axial_point", new String[] {"p", "a", "l"}, 6,
            new Measured[] {p, a, l}, -1);
    }
    /** fef axial point with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 6 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefAxialPointPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("fef_axial_point", new String[] {"p", "a", "l"}, 6,
            value, stdDev, corr, -1);
    }
    /** fef thermal with measured inputs (the plain call is above).
     * @param e measured input e, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param alpha measured input alpha, one measured number (value, std_dev)
     * @param dt measured input dt, one measured number (value, std_dev)
     * @param dtGrad measured input dt_grad, one measured number (value, std_dev)
     * @param depth measured input depth, one measured number (value, std_dev)
     * @return 6 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefThermal(Measured e, Measured a, Measured i, Measured alpha, Measured dt, Measured dtGrad, Measured depth) {
        return Uncertainty.run("fef_thermal", new String[] {"e", "a", "i", "alpha", "dt", "dt_grad", "depth"}, 6,
            new Measured[] {e, a, i, alpha, dt, dtGrad, depth}, -1);
    }
    /** fef thermal with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 6 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] fefThermalPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("fef_thermal", new String[] {"e", "a", "i", "alpha", "dt", "dt_grad", "depth"}, 6,
            value, stdDev, corr, -1);
    }
    /** frame3d local stiffness with measured inputs (the plain call is above).
     * @param e measured input e, one measured number (value, std_dev)
     * @param g measured input g, one measured number (value, std_dev)
     * @param area measured input area, one measured number (value, std_dev)
     * @param iy measured input iy, one measured number (value, std_dev)
     * @param iz measured input iz, one measured number (value, std_dev)
     * @param j measured input j, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @return 144 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frame3dLocalStiffness(Measured e, Measured g, Measured area, Measured iy, Measured iz, Measured j, Measured l) {
        return Uncertainty.run("frame3d_local_stiffness", new String[] {"e", "g", "area", "iy", "iz", "j", "l"}, 144,
            new Measured[] {e, g, area, iy, iz, j, l}, -1);
    }
    /** frame3d local stiffness with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 144 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frame3dLocalStiffnessPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("frame3d_local_stiffness", new String[] {"e", "g", "area", "iy", "iz", "j", "l"}, 144,
            value, stdDev, corr, -1);
    }
    /** frame3d amplify p delta af with measured inputs (the plain call is above).
     * @param firstOrder measured input first_order, one measured number (value, std_dev)
     * @param p measured input p, one measured number (value, std_dev)
     * @param pCr measured input p_cr, one measured number (value, std_dev)
     * @return 1 output, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frame3dAmplifyPDeltaAf(Measured firstOrder, Measured p, Measured pCr) {
        return Uncertainty.run("frame3d_amplify_p_delta_af", new String[] {"first_order", "p", "p_cr"}, 1,
            new Measured[] {firstOrder, p, pCr}, -1);
    }
    /** frame3d amplify p delta af with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 1 output, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frame3dAmplifyPDeltaAfPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("frame3d_amplify_p_delta_af", new String[] {"first_order", "p", "p_cr"}, 1,
            value, stdDev, corr, -1);
    }
    /** frame global stiffness with measured inputs (the plain call is above).
     * @param e measured input e, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param s0 measured input s0, one measured number (value, std_dev)
     * @param s1 measured input s1, one measured number (value, std_dev)
     * @param t0 measured input t0, one measured number (value, std_dev)
     * @param t1 measured input t1, one measured number (value, std_dev)
     * @return 36 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frameGlobalStiffness(Measured e, Measured a, Measured i, Measured s0, Measured s1, Measured t0, Measured t1) {
        return Uncertainty.run("frame_global_stiffness", new String[] {"e", "a", "i", "s0", "s1", "t0", "t1"}, 36,
            new Measured[] {e, a, i, s0, s1, t0, t1}, -1);
    }
    /** frame global stiffness with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 36 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frameGlobalStiffnessPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("frame_global_stiffness", new String[] {"e", "a", "i", "s0", "s1", "t0", "t1"}, 36,
            value, stdDev, corr, -1);
    }
    /** truss global stiffness with measured inputs (the plain call is above).
     * @param e measured input e, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param s0 measured input s0, one measured number (value, std_dev)
     * @param s1 measured input s1, one measured number (value, std_dev)
     * @param t0 measured input t0, one measured number (value, std_dev)
     * @param t1 measured input t1, one measured number (value, std_dev)
     * @return 16 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] trussGlobalStiffness(Measured e, Measured a, Measured s0, Measured s1, Measured t0, Measured t1) {
        return Uncertainty.run("truss_global_stiffness", new String[] {"e", "a", "s0", "s1", "t0", "t1"}, 16,
            new Measured[] {e, a, s0, s1, t0, t1}, -1);
    }
    /** truss global stiffness with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 16 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] trussGlobalStiffnessPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("truss_global_stiffness", new String[] {"e", "a", "s0", "s1", "t0", "t1"}, 16,
            value, stdDev, corr, -1);
    }
    /** frame global geometric stiffness with measured inputs (the plain call is above).
     * @param n measured input n, one measured number (value, std_dev)
     * @param s0 measured input s0, one measured number (value, std_dev)
     * @param s1 measured input s1, one measured number (value, std_dev)
     * @param t0 measured input t0, one measured number (value, std_dev)
     * @param t1 measured input t1, one measured number (value, std_dev)
     * @return 36 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frameGlobalGeometricStiffness(Measured n, Measured s0, Measured s1, Measured t0, Measured t1) {
        return Uncertainty.run("frame_global_geometric_stiffness", new String[] {"n", "s0", "s1", "t0", "t1"}, 36,
            new Measured[] {n, s0, s1, t0, t1}, -1);
    }
    /** frame global geometric stiffness with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 36 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frameGlobalGeometricStiffnessPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("frame_global_geometric_stiffness", new String[] {"n", "s0", "s1", "t0", "t1"}, 36,
            value, stdDev, corr, -1);
    }
    /** frame3d global stiffness with measured inputs (the plain call is above).
     * @param e measured input e, one measured number (value, std_dev)
     * @param g measured input g, one measured number (value, std_dev)
     * @param area measured input area, one measured number (value, std_dev)
     * @param iy measured input iy, one measured number (value, std_dev)
     * @param iz measured input iz, one measured number (value, std_dev)
     * @param j measured input j, one measured number (value, std_dev)
     * @param s0 measured input s0, one measured number (value, std_dev)
     * @param s1 measured input s1, one measured number (value, std_dev)
     * @param s2 measured input s2, one measured number (value, std_dev)
     * @param t0 measured input t0, one measured number (value, std_dev)
     * @param t1 measured input t1, one measured number (value, std_dev)
     * @param t2 measured input t2, one measured number (value, std_dev)
     * @param u0 measured input u0, one measured number (value, std_dev)
     * @param u1 measured input u1, one measured number (value, std_dev)
     * @param u2 measured input u2, one measured number (value, std_dev)
     * @return 144 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frame3dGlobalStiffness(Measured e, Measured g, Measured area, Measured iy, Measured iz, Measured j, Measured s0, Measured s1, Measured s2, Measured t0, Measured t1, Measured t2, Measured u0, Measured u1, Measured u2) {
        return Uncertainty.run("frame3d_global_stiffness", new String[] {"e", "g", "area", "iy", "iz", "j", "s0", "s1", "s2", "t0", "t1", "t2", "u0", "u1", "u2"}, 144,
            new Measured[] {e, g, area, iy, iz, j, s0, s1, s2, t0, t1, t2, u0, u1, u2}, -1);
    }
    /** frame3d global stiffness with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 144 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] frame3dGlobalStiffnessPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("frame3d_global_stiffness", new String[] {"e", "g", "area", "iy", "iz", "j", "s0", "s1", "s2", "t0", "t1", "t2", "u0", "u1", "u2"}, 144,
            value, stdDev, corr, -1);
    }
    /** local load with measured inputs (the plain call is above).
     * @param qx measured input qx, one measured number (value, std_dev)
     * @param qy measured input qy, one measured number (value, std_dev)
     * @param s0 measured input s0, one measured number (value, std_dev)
     * @param s1 measured input s1, one measured number (value, std_dev)
     * @param t0 measured input t0, one measured number (value, std_dev)
     * @param t1 measured input t1, one measured number (value, std_dev)
     * @return 2 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] localLoad(Measured qx, Measured qy, Measured s0, Measured s1, Measured t0, Measured t1) {
        return Uncertainty.run("local_load", new String[] {"qx", "qy", "s0", "s1", "t0", "t1"}, 2,
            new Measured[] {qx, qy, s0, s1, t0, t1}, -1);
    }
    /** local load with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 2 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] localLoadPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("local_load", new String[] {"qx", "qy", "s0", "s1", "t0", "t1"}, 2,
            value, stdDev, corr, -1);
    }
    /** projected load with measured inputs (the plain call is above).
     * @param qy measured input qy, one measured number (value, std_dev)
     * @param s0 measured input s0, one measured number (value, std_dev)
     * @param s1 measured input s1, one measured number (value, std_dev)
     * @param t0 measured input t0, one measured number (value, std_dev)
     * @param t1 measured input t1, one measured number (value, std_dev)
     * @return 2 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] projectedLoad(Measured qy, Measured s0, Measured s1, Measured t0, Measured t1) {
        return Uncertainty.run("projected_load", new String[] {"qy", "s0", "s1", "t0", "t1"}, 2,
            new Measured[] {qy, s0, s1, t0, t1}, -1);
    }
    /** projected load with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 2 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] projectedLoadPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("projected_load", new String[] {"qy", "s0", "s1", "t0", "t1"}, 2,
            value, stdDev, corr, -1);
    }
    /** timoshenko global stiffness with measured inputs (the plain call is above).
     * @param e measured input e, one measured number (value, std_dev)
     * @param g measured input g, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param aShear measured input a_shear, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param s0 measured input s0, one measured number (value, std_dev)
     * @param s1 measured input s1, one measured number (value, std_dev)
     * @param t0 measured input t0, one measured number (value, std_dev)
     * @param t1 measured input t1, one measured number (value, std_dev)
     * @return 36 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] timoshenkoGlobalStiffness(Measured e, Measured g, Measured a, Measured aShear, Measured i, Measured s0, Measured s1, Measured t0, Measured t1) {
        return Uncertainty.run("timoshenko_global_stiffness", new String[] {"e", "g", "a", "a_shear", "i", "s0", "s1", "t0", "t1"}, 36,
            new Measured[] {e, g, a, aShear, i, s0, s1, t0, t1}, -1);
    }
    /** timoshenko global stiffness with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 36 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] timoshenkoGlobalStiffnessPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("timoshenko_global_stiffness", new String[] {"e", "g", "a", "a_shear", "i", "s0", "s1", "t0", "t1"}, 36,
            value, stdDev, corr, -1);
    }
    /** released fixed end with measured inputs (the plain call is above).
     * @param l measured input l, one measured number (value, std_dev)
     * @param f0 measured input f0, one measured number (value, std_dev)
     * @param f1 measured input f1, one measured number (value, std_dev)
     * @param f2 measured input f2, one measured number (value, std_dev)
     * @param f3 measured input f3, one measured number (value, std_dev)
     * @param f4 measured input f4, one measured number (value, std_dev)
     * @param f5 measured input f5, one measured number (value, std_dev)
     * @param release release code, exact, as in the plain call
     * @return 6 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] releasedFixedEnd(Measured l, Measured f0, Measured f1, Measured f2, Measured f3, Measured f4, Measured f5, int release) {
        return Uncertainty.run("released_fixed_end", new String[] {"l", "f0", "f1", "f2", "f3", "f4", "f5"}, 6,
            new Measured[] {l, f0, f1, f2, f3, f4, f5}, release);
    }
    /** released fixed end with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @param release release code, exact, as in the plain call
     * @return 6 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] releasedFixedEndPropagate(double[] value, double[] stdDev,
                                              double[] corr, int release) {
        return Uncertainty.propagate("released_fixed_end", new String[] {"l", "f0", "f1", "f2", "f3", "f4", "f5"}, 6,
            value, stdDev, corr, release);
    }
    /** spring fixed end with measured inputs (the plain call is above).
     * @param e measured input e, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @param k1 measured input k1, one measured number (value, std_dev)
     * @param k2 measured input k2, one measured number (value, std_dev)
     * @param f0 measured input f0, one measured number (value, std_dev)
     * @param f1 measured input f1, one measured number (value, std_dev)
     * @param f2 measured input f2, one measured number (value, std_dev)
     * @param f3 measured input f3, one measured number (value, std_dev)
     * @param f4 measured input f4, one measured number (value, std_dev)
     * @param f5 measured input f5, one measured number (value, std_dev)
     * @return 6 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] springFixedEnd(Measured e, Measured i, Measured l, Measured k1, Measured k2, Measured f0, Measured f1, Measured f2, Measured f3, Measured f4, Measured f5) {
        return Uncertainty.run("spring_fixed_end", new String[] {"e", "i", "l", "k1", "k2", "f0", "f1", "f2", "f3", "f4", "f5"}, 6,
            new Measured[] {e, i, l, k1, k2, f0, f1, f2, f3, f4, f5}, -1);
    }
    /** spring fixed end with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 6 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] springFixedEndPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("spring_fixed_end", new String[] {"e", "i", "l", "k1", "k2", "f0", "f1", "f2", "f3", "f4", "f5"}, 6,
            value, stdDev, corr, -1);
    }
    /** section forces with measured inputs (the plain call is above).
     * @param q0 measured input q0, one measured number (value, std_dev)
     * @param q1 measured input q1, one measured number (value, std_dev)
     * @param q2 measured input q2, one measured number (value, std_dev)
     * @param q3 measured input q3, one measured number (value, std_dev)
     * @param q4 measured input q4, one measured number (value, std_dev)
     * @param q5 measured input q5, one measured number (value, std_dev)
     * @param w measured input w, one measured number (value, std_dev)
     * @param n measured input n, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @param x measured input x, one measured number (value, std_dev)
     * @return 3 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionForces(Measured q0, Measured q1, Measured q2, Measured q3, Measured q4, Measured q5, Measured w, Measured n, Measured l, Measured x) {
        return Uncertainty.run("section_forces", new String[] {"q0", "q1", "q2", "q3", "q4", "q5", "w", "n", "l", "x"}, 3,
            new Measured[] {q0, q1, q2, q3, q4, q5, w, n, l, x}, -1);
    }
    /** section forces with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 3 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionForcesPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("section_forces", new String[] {"q0", "q1", "q2", "q3", "q4", "q5", "w", "n", "l", "x"}, 3,
            value, stdDev, corr, -1);
    }
    /** section deflection with measured inputs (the plain call is above).
     * @param d0 measured input d0, one measured number (value, std_dev)
     * @param d1 measured input d1, one measured number (value, std_dev)
     * @param d2 measured input d2, one measured number (value, std_dev)
     * @param d3 measured input d3, one measured number (value, std_dev)
     * @param d4 measured input d4, one measured number (value, std_dev)
     * @param d5 measured input d5, one measured number (value, std_dev)
     * @param e measured input e, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param w measured input w, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @param x measured input x, one measured number (value, std_dev)
     * @return 2 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionDeflection(Measured d0, Measured d1, Measured d2, Measured d3, Measured d4, Measured d5, Measured e, Measured i, Measured w, Measured l, Measured x) {
        return Uncertainty.run("section_deflection", new String[] {"d0", "d1", "d2", "d3", "d4", "d5", "e", "i", "w", "l", "x"}, 2,
            new Measured[] {d0, d1, d2, d3, d4, d5, e, i, w, l, x}, -1);
    }
    /** section deflection with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 2 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionDeflectionPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("section_deflection", new String[] {"d0", "d1", "d2", "d3", "d4", "d5", "e", "i", "w", "l", "x"}, 2,
            value, stdDev, corr, -1);
    }
    /** section forces point with measured inputs (the plain call is above).
     * @param q0 measured input q0, one measured number (value, std_dev)
     * @param q1 measured input q1, one measured number (value, std_dev)
     * @param q2 measured input q2, one measured number (value, std_dev)
     * @param q3 measured input q3, one measured number (value, std_dev)
     * @param q4 measured input q4, one measured number (value, std_dev)
     * @param q5 measured input q5, one measured number (value, std_dev)
     * @param p measured input p, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @param x measured input x, one measured number (value, std_dev)
     * @return 3 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionForcesPoint(Measured q0, Measured q1, Measured q2, Measured q3, Measured q4, Measured q5, Measured p, Measured a, Measured l, Measured x) {
        return Uncertainty.run("section_forces_point", new String[] {"q0", "q1", "q2", "q3", "q4", "q5", "p", "a", "l", "x"}, 3,
            new Measured[] {q0, q1, q2, q3, q4, q5, p, a, l, x}, -1);
    }
    /** section forces point with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 3 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionForcesPointPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("section_forces_point", new String[] {"q0", "q1", "q2", "q3", "q4", "q5", "p", "a", "l", "x"}, 3,
            value, stdDev, corr, -1);
    }
    /** section forces couple with measured inputs (the plain call is above).
     * @param q0 measured input q0, one measured number (value, std_dev)
     * @param q1 measured input q1, one measured number (value, std_dev)
     * @param q2 measured input q2, one measured number (value, std_dev)
     * @param q3 measured input q3, one measured number (value, std_dev)
     * @param q4 measured input q4, one measured number (value, std_dev)
     * @param q5 measured input q5, one measured number (value, std_dev)
     * @param m measured input m, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @param x measured input x, one measured number (value, std_dev)
     * @return 3 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionForcesCouple(Measured q0, Measured q1, Measured q2, Measured q3, Measured q4, Measured q5, Measured m, Measured a, Measured l, Measured x) {
        return Uncertainty.run("section_forces_couple", new String[] {"q0", "q1", "q2", "q3", "q4", "q5", "m", "a", "l", "x"}, 3,
            new Measured[] {q0, q1, q2, q3, q4, q5, m, a, l, x}, -1);
    }
    /** section forces couple with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 3 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionForcesCouplePropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("section_forces_couple", new String[] {"q0", "q1", "q2", "q3", "q4", "q5", "m", "a", "l", "x"}, 3,
            value, stdDev, corr, -1);
    }
    /** section forces linear with measured inputs (the plain call is above).
     * @param q0 measured input q0, one measured number (value, std_dev)
     * @param q1 measured input q1, one measured number (value, std_dev)
     * @param q2 measured input q2, one measured number (value, std_dev)
     * @param q3 measured input q3, one measured number (value, std_dev)
     * @param q4 measured input q4, one measured number (value, std_dev)
     * @param q5 measured input q5, one measured number (value, std_dev)
     * @param w1 measured input w1, one measured number (value, std_dev)
     * @param w2 measured input w2, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param b measured input b, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @param x measured input x, one measured number (value, std_dev)
     * @return 3 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionForcesLinear(Measured q0, Measured q1, Measured q2, Measured q3, Measured q4, Measured q5, Measured w1, Measured w2, Measured a, Measured b, Measured l, Measured x) {
        return Uncertainty.run("section_forces_linear", new String[] {"q0", "q1", "q2", "q3", "q4", "q5", "w1", "w2", "a", "b", "l", "x"}, 3,
            new Measured[] {q0, q1, q2, q3, q4, q5, w1, w2, a, b, l, x}, -1);
    }
    /** section forces linear with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 3 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionForcesLinearPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("section_forces_linear", new String[] {"q0", "q1", "q2", "q3", "q4", "q5", "w1", "w2", "a", "b", "l", "x"}, 3,
            value, stdDev, corr, -1);
    }
    /** section deflection point with measured inputs (the plain call is above).
     * @param d0 measured input d0, one measured number (value, std_dev)
     * @param d1 measured input d1, one measured number (value, std_dev)
     * @param d2 measured input d2, one measured number (value, std_dev)
     * @param d3 measured input d3, one measured number (value, std_dev)
     * @param d4 measured input d4, one measured number (value, std_dev)
     * @param d5 measured input d5, one measured number (value, std_dev)
     * @param e measured input e, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param p measured input p, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @param x measured input x, one measured number (value, std_dev)
     * @return 2 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionDeflectionPoint(Measured d0, Measured d1, Measured d2, Measured d3, Measured d4, Measured d5, Measured e, Measured i, Measured p, Measured a, Measured l, Measured x) {
        return Uncertainty.run("section_deflection_point", new String[] {"d0", "d1", "d2", "d3", "d4", "d5", "e", "i", "p", "a", "l", "x"}, 2,
            new Measured[] {d0, d1, d2, d3, d4, d5, e, i, p, a, l, x}, -1);
    }
    /** section deflection point with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 2 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionDeflectionPointPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("section_deflection_point", new String[] {"d0", "d1", "d2", "d3", "d4", "d5", "e", "i", "p", "a", "l", "x"}, 2,
            value, stdDev, corr, -1);
    }
    /** section deflection couple with measured inputs (the plain call is above).
     * @param d0 measured input d0, one measured number (value, std_dev)
     * @param d1 measured input d1, one measured number (value, std_dev)
     * @param d2 measured input d2, one measured number (value, std_dev)
     * @param d3 measured input d3, one measured number (value, std_dev)
     * @param d4 measured input d4, one measured number (value, std_dev)
     * @param d5 measured input d5, one measured number (value, std_dev)
     * @param e measured input e, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param m measured input m, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @param x measured input x, one measured number (value, std_dev)
     * @return 2 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionDeflectionCouple(Measured d0, Measured d1, Measured d2, Measured d3, Measured d4, Measured d5, Measured e, Measured i, Measured m, Measured a, Measured l, Measured x) {
        return Uncertainty.run("section_deflection_couple", new String[] {"d0", "d1", "d2", "d3", "d4", "d5", "e", "i", "m", "a", "l", "x"}, 2,
            new Measured[] {d0, d1, d2, d3, d4, d5, e, i, m, a, l, x}, -1);
    }
    /** section deflection couple with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 2 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionDeflectionCouplePropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("section_deflection_couple", new String[] {"d0", "d1", "d2", "d3", "d4", "d5", "e", "i", "m", "a", "l", "x"}, 2,
            value, stdDev, corr, -1);
    }
    /** section deflection linear with measured inputs (the plain call is above).
     * @param d0 measured input d0, one measured number (value, std_dev)
     * @param d1 measured input d1, one measured number (value, std_dev)
     * @param d2 measured input d2, one measured number (value, std_dev)
     * @param d3 measured input d3, one measured number (value, std_dev)
     * @param d4 measured input d4, one measured number (value, std_dev)
     * @param d5 measured input d5, one measured number (value, std_dev)
     * @param e measured input e, one measured number (value, std_dev)
     * @param i measured input i, one measured number (value, std_dev)
     * @param w1 measured input w1, one measured number (value, std_dev)
     * @param w2 measured input w2, one measured number (value, std_dev)
     * @param a measured input a, one measured number (value, std_dev)
     * @param b measured input b, one measured number (value, std_dev)
     * @param l measured input l, one measured number (value, std_dev)
     * @param x measured input x, one measured number (value, std_dev)
     * @return 2 outputs, in the order of the plain call
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionDeflectionLinear(Measured d0, Measured d1, Measured d2, Measured d3, Measured d4, Measured d5, Measured e, Measured i, Measured w1, Measured w2, Measured a, Measured b, Measured l, Measured x) {
        return Uncertainty.run("section_deflection_linear", new String[] {"d0", "d1", "d2", "d3", "d4", "d5", "e", "i", "w1", "w2", "a", "b", "l", "x"}, 2,
            new Measured[] {d0, d1, d2, d3, d4, d5, e, i, w1, w2, a, b, l, x}, -1);
    }
    /** section deflection linear with arrays and a correlation matrix.
     * @param value nominal values, in the order of the plain call
     * @param stdDev standard deviations, same length; 0 is an exact input
     * @param corr correlation matrix, row-major; null is independent
     * @return 2 outputs, each with its gradient
     * @throws FrameException if the C library rejects the input
     */
    public static Uncertain[] sectionDeflectionLinearPropagate(double[] value, double[] stdDev,
                                              double[] corr) {
        return Uncertainty.propagate("section_deflection_linear", new String[] {"d0", "d1", "d2", "d3", "d4", "d5", "e", "i", "w1", "w2", "a", "b", "l", "x"}, 2,
            value, stdDev, corr, -1);
    }
    // END GENERATED UNCERTAIN
}
