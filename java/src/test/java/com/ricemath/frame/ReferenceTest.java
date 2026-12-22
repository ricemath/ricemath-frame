package com.ricemath.frame;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
/** Compares Java calls with independently invoked C results. */
public final class ReferenceTest {
private ReferenceTest() { }
private static int row;
private static List<String> rows;
private static void compare(String name, Object... arrays) {
String[] fields = rows.get(row++).split("\t");
if (!fields[0].equals(name)) throw new AssertionError(name);
int k = 1;
for (Object array : arrays) {
int n = java.lang.reflect.Array.getLength(array);
for (int i = 0; i < n; i++) {
double got = ((Number)java.lang.reflect.Array.get(array, i)).doubleValue();
double want = Double.parseDouble(fields[k++]);
if (Double.doubleToLongBits(got) != Double.doubleToLongBits(want)) throw new AssertionError(name + " got " + got + " expected " + want);
}}
if (k != fields.length) throw new AssertionError("output count " + name);
}
/** Run comparisons.
 * @param args C result path
 * @throws Exception if a comparison fails
 */
public static void main(String[] args) throws Exception {
rows = Files.readAllLines(Path.of(args[0]));
{
double[] result = Frame.frameLocalStiffness(200.0, 1.0, 3.0, 4.0);
compare("frame_local_stiffness", result);
}
{
float[] result = Frame.frameLocalStiffness(200.0f, 1.0f, 3.0f, 4.0f);
compare("frame_local_stiffness_f32", result);
}
{
double[] start = new double[] {0.0, 0.0};
double[] end = new double[] {4.0, 0.0};
double[] result = Frame.frameGlobalStiffness(200.0, 1.0, 3.0, start, end);
compare("frame_global_stiffness", result);
}
{
float[] start = new float[] {0.0f, 0.0f};
float[] end = new float[] {4.0f, 0.0f};
float[] result = Frame.frameGlobalStiffness(200.0f, 1.0f, 3.0f, start, end);
compare("frame_global_stiffness_f32", result);
}
{
double[] start = new double[] {0.0, 0.0};
double[] end = new double[] {4.0, 0.0};
double[] result = Frame.trussGlobalStiffness(200.0, 1.0, start, end);
compare("truss_global_stiffness", result);
}
{
float[] start = new float[] {0.0f, 0.0f};
float[] end = new float[] {4.0f, 0.0f};
float[] result = Frame.trussGlobalStiffness(200.0f, 1.0f, start, end);
compare("truss_global_stiffness_f32", result);
}
{
double[] result = Frame.releasedLocalStiffness(200.0, 1.0, 3.0, 4.0, 2);
compare("released_local_stiffness", result);
}
{
float[] result = Frame.releasedLocalStiffness(200.0f, 1.0f, 3.0f, 4.0f, 2);
compare("released_local_stiffness_f32", result);
}
{
double[] fef = new double[] {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double[] result = Frame.releasedFixedEnd(4.0, fef, 2);
compare("released_fixed_end", result);
}
{
float[] fef = new float[] {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f};
float[] result = Frame.releasedFixedEnd(4.0f, fef, 2);
compare("released_fixed_end_f32", result);
}
{
double[] start = new double[] {0.0, 0.0};
double[] end = new double[] {4.0, 0.0};
double[] result = Frame.localLoad(1.0, 1.0, start, end);
compare("local_load", result);
}
{
float[] start = new float[] {0.0f, 0.0f};
float[] end = new float[] {4.0f, 0.0f};
float[] result = Frame.localLoad(1.0f, 1.0f, start, end);
compare("local_load_f32", result);
}
{
double[] start = new double[] {0.0, 0.0};
double[] end = new double[] {4.0, 0.0};
double[] result = Frame.projectedLoad(1.0, start, end);
compare("projected_load", result);
}
{
float[] start = new float[] {0.0f, 0.0f};
float[] end = new float[] {4.0f, 0.0f};
float[] result = Frame.projectedLoad(1.0f, start, end);
compare("projected_load_f32", result);
}
{
double[] result = Frame.fefUniform(-2.0, 4.0);
compare("fef_uniform", result);
}
{
float[] result = Frame.fefUniform(-2.0f, 4.0f);
compare("fef_uniform_f32", result);
}
{
double[] result = Frame.fefPartialUniform(-2.0, 1.0, 3.0, 4.0);
compare("fef_partial_uniform", result);
}
{
float[] result = Frame.fefPartialUniform(-2.0f, 1.0f, 3.0f, 4.0f);
compare("fef_partial_uniform_f32", result);
}
{
double[] result = Frame.fefPoint(1.0, 1.0, 4.0);
compare("fef_point", result);
}
{
float[] result = Frame.fefPoint(1.0f, 1.0f, 4.0f);
compare("fef_point_f32", result);
}
{
double[] result = Frame.fefCouple(1.0, 1.0, 4.0);
compare("fef_couple", result);
}
{
float[] result = Frame.fefCouple(1.0f, 1.0f, 4.0f);
compare("fef_couple_f32", result);
}
{
double[] result = Frame.fefLinear(-2.0, -3.0, 1.0, 3.0, 4.0);
compare("fef_linear", result);
}
{
float[] result = Frame.fefLinear(-2.0f, -3.0f, 1.0f, 3.0f, 4.0f);
compare("fef_linear_f32", result);
}
{
double[] result = Frame.fefAxialUniform(2.0, 4.0);
compare("fef_axial_uniform", result);
}
{
float[] result = Frame.fefAxialUniform(2.0f, 4.0f);
compare("fef_axial_uniform_f32", result);
}
{
double[] result = Frame.fefAxialPoint(1.0, 1.0, 4.0);
compare("fef_axial_point", result);
}
{
float[] result = Frame.fefAxialPoint(1.0f, 1.0f, 4.0f);
compare("fef_axial_point_f32", result);
}
{
double[] result = Frame.fefThermal(200.0, 1.0, 3.0, 0.001, 3.0, 2.0, 2.0);
compare("fef_thermal", result);
}
{
float[] result = Frame.fefThermal(200.0f, 1.0f, 3.0f, 0.001f, 3.0f, 2.0f, 2.0f);
compare("fef_thermal_f32", result);
}
{
double[] q = new double[] {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double[] result = Frame.sectionForces(q, -2.0, 2.0, 4.0, 2.0);
compare("section_forces", result);
}
{
float[] q = new float[] {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f};
float[] result = Frame.sectionForces(q, -2.0f, 2.0f, 4.0f, 2.0f);
compare("section_forces_f32", result);
}
{
double[] d = new double[] {0.0, 0.0, 0.0, 0.1, 0.2, 0.3};
double[] result = Frame.sectionDeflection(d, 200.0, 3.0, -2.0, 4.0, 2.0);
compare("section_deflection", result);
}
{
float[] d = new float[] {0.0f, 0.0f, 0.0f, 0.1f, 0.2f, 0.3f};
float[] result = Frame.sectionDeflection(d, 200.0f, 3.0f, -2.0f, 4.0f, 2.0f);
compare("section_deflection_f32", result);
}
{
double[] q = new double[] {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double[] result = Frame.sectionForcesPoint(q, 1.0, 1.0, 4.0, 2.0);
compare("section_forces_point", result);
}
{
float[] q = new float[] {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f};
float[] result = Frame.sectionForcesPoint(q, 1.0f, 1.0f, 4.0f, 2.0f);
compare("section_forces_point_f32", result);
}
{
double[] q = new double[] {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double[] result = Frame.sectionForcesLinear(q, -2.0, -3.0, 1.0, 3.0, 4.0, 2.0);
compare("section_forces_linear", result);
}
{
float[] q = new float[] {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f};
float[] result = Frame.sectionForcesLinear(q, -2.0f, -3.0f, 1.0f, 3.0f, 4.0f, 2.0f);
compare("section_forces_linear_f32", result);
}
{
double[] q = new double[] {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double[] result = Frame.sectionForcesCouple(q, 1.0, 1.0, 4.0, 2.0);
compare("section_forces_couple", result);
}
{
float[] q = new float[] {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f};
float[] result = Frame.sectionForcesCouple(q, 1.0f, 1.0f, 4.0f, 2.0f);
compare("section_forces_couple_f32", result);
}
{
double[] d = new double[] {0.0, 0.0, 0.0, 0.1, 0.2, 0.3};
double[] result = Frame.sectionDeflectionPoint(d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0);
compare("section_deflection_point", result);
}
{
float[] d = new float[] {0.0f, 0.0f, 0.0f, 0.1f, 0.2f, 0.3f};
float[] result = Frame.sectionDeflectionPoint(d, 200.0f, 3.0f, 1.0f, 1.0f, 4.0f, 2.0f);
compare("section_deflection_point_f32", result);
}
{
double[] d = new double[] {0.0, 0.0, 0.0, 0.1, 0.2, 0.3};
double[] result = Frame.sectionDeflectionCouple(d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0);
compare("section_deflection_couple", result);
}
{
float[] d = new float[] {0.0f, 0.0f, 0.0f, 0.1f, 0.2f, 0.3f};
float[] result = Frame.sectionDeflectionCouple(d, 200.0f, 3.0f, 1.0f, 1.0f, 4.0f, 2.0f);
compare("section_deflection_couple_f32", result);
}
{
double[] d = new double[] {0.0, 0.0, 0.0, 0.1, 0.2, 0.3};
double[] load = new double[] {-1.0, -2.0, 1.0, 3.0};
double[] result = Frame.sectionDeflectionLinear(d, 200.0, 3.0, load, 4.0, 2.0);
compare("section_deflection_linear", result);
}
{
float[] d = new float[] {0.0f, 0.0f, 0.0f, 0.1f, 0.2f, 0.3f};
float[] load = new float[] {-1.0f, -2.0f, 1.0f, 3.0f};
float[] result = Frame.sectionDeflectionLinear(d, 200.0f, 3.0f, load, 4.0f, 2.0f);
compare("section_deflection_linear_f32", result);
}
{
double[] a = new double[] {4.0, 1.0, 1.0, 3.0};
double[] b = new double[] {1.0, 2.0};
Frame.ldltSolve(a, 4L, b, 2L);
compare("ldlt_solve", a, b);
}
{
float[] a = new float[] {4.0f, 1.0f, 1.0f, 3.0f};
float[] b = new float[] {1.0f, 2.0f};
Frame.ldltSolve(a, 4L, b, 2L);
compare("ldlt_solve_f32", a, b);
}
{
double[] start = new double[] {0.0, 0.0, 0.0};
double[] end = new double[] {4.0, 0.0, 0.0};
double[] up = new double[] {0.0, 0.0, 1.0};
double[] result = Frame.frame3dRotation(start, end, up);
compare("frame3d_rotation", result);
}
{
double[] result = Frame.frame3dLocalStiffness(200.0, 80.0, 2.0, 3.0, 4.0, 1.0, 4.0);
compare("frame3d_local_stiffness", result);
}
{
double[] start = new double[] {0.0, 0.0, 0.0};
double[] end = new double[] {4.0, 0.0, 0.0};
double[] up = new double[] {0.0, 0.0, 1.0};
double[] result = Frame.frame3dGlobalStiffness(200.0, 80.0, 2.0, 3.0, 4.0, 1.0, start, end, up);
compare("frame3d_global_stiffness", result);
}
{
double result = Frame.frame3dAmplifyPDeltaAf(2.0, 1.0, 10.0);
compare("frame3d_amplify_p_delta_af", new double[] {result});
}
{
double[] cases = new double[] {1.0, 2.0, 3.0, 4.0};
double[] factors = new double[] {2.0, 3.0};
double[] out = new double[] {0.0, 0.0};
Frame.frame3dCombine(cases, factors, 2L, 2L, out);
compare("frame3d_combine", out);
}
{
float[] start = new float[] {0.0f, 0.0f, 0.0f};
float[] end = new float[] {4.0f, 0.0f, 0.0f};
float[] up = new float[] {0.0f, 0.0f, 1.0f};
float[] result = Frame.frame3dRotation(start, end, up);
compare("frame3d_rotation_f32", result);
}
{
float[] result = Frame.frame3dLocalStiffness(200.0f, 80.0f, 2.0f, 3.0f, 4.0f, 1.0f, 4.0f);
compare("frame3d_local_stiffness_f32", result);
}
{
float[] start = new float[] {0.0f, 0.0f, 0.0f};
float[] end = new float[] {4.0f, 0.0f, 0.0f};
float[] up = new float[] {0.0f, 0.0f, 1.0f};
float[] result = Frame.frame3dGlobalStiffness(200.0f, 80.0f, 2.0f, 3.0f, 4.0f, 1.0f, start, end, up);
compare("frame3d_global_stiffness_f32", result);
}
{
float result = Frame.frame3dAmplifyPDeltaAf(2.0f, 1.0f, 10.0f);
compare("frame3d_amplify_p_delta_af_f32", new float[] {result});
}
{
float[] cases = new float[] {1.0f, 2.0f, 3.0f, 4.0f};
float[] factors = new float[] {2.0f, 3.0f};
float[] out = new float[] {0.0f, 0.0f};
Frame.frame3dCombine(cases, factors, 2L, 2L, out);
compare("frame3d_combine_f32", out);
}
{
double[] result = Frame.inclinedRotation(0.6, 0.8);
compare("inclined_rotation", result);
}
{
double[] k = new double[] {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0};
double[] f = new double[] {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
Frame.inclinedRestrain(k, 36L, f, 6L, 1L, 0.6, 0.8);
compare("inclined_restrain", k, f);
}
{
double[] v = new double[] {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
Frame.inclinedRestore(v, 6L, 1L, 0.6, 0.8);
compare("inclined_restore", v);
}
{
double[] a = new double[] {4.0, 1.0, 1.0, 3.0};
long result = Frame.halfBandwidth(a, 4L, 2L);
compare("half_bandwidth", new long[] {result});
}
{
double[] a = new double[] {4.0, 1.0, 1.0, 3.0};
double[] band = new double[] {4.0, 0.0, 3.0, 1.0};
Frame.bandFromDense(a, 4L, 2L, 1L, band, 4L);
compare("band_from_dense", band);
}
{
double[] band = new double[] {4.0, 0.0, 3.0, 1.0};
double[] b = new double[] {1.0, 2.0};
Frame.bandLdltSolve(band, 4L, 1L, b, 2L);
compare("band_ldlt_solve", band, b);
}
{
float[] result = Frame.inclinedRotation(0.6f, 0.8f);
compare("inclined_rotation_f32", result);
}
{
float[] k = new float[] {1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f};
float[] f = new float[] {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f};
Frame.inclinedRestrain(k, 36L, f, 6L, 1L, 0.6f, 0.8f);
compare("inclined_restrain_f32", k, f);
}
{
float[] v = new float[] {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f};
Frame.inclinedRestore(v, 6L, 1L, 0.6f, 0.8f);
compare("inclined_restore_f32", v);
}
{
float[] a = new float[] {4.0f, 1.0f, 1.0f, 3.0f};
long result = Frame.halfBandwidth(a, 4L, 2L);
compare("half_bandwidth_f32", new long[] {result});
}
{
float[] a = new float[] {4.0f, 1.0f, 1.0f, 3.0f};
float[] band = new float[] {4.0f, 0.0f, 3.0f, 1.0f};
Frame.bandFromDense(a, 4L, 2L, 1L, band, 4L);
compare("band_from_dense_f32", band);
}
{
float[] band = new float[] {4.0f, 0.0f, 3.0f, 1.0f};
float[] b = new float[] {1.0f, 2.0f};
Frame.bandLdltSolve(band, 4L, 1L, b, 2L);
compare("band_ldlt_solve_f32", band, b);
}
{
long result = Frame.workLen(2L);
compare("work_len", new long[] {result});
}
{
double[] result = Frame.frameLocalGeometricStiffness(2.0, 4.0);
compare("frame_local_geometric_stiffness", result);
}
{
float[] result = Frame.frameLocalGeometricStiffness(2.0f, 4.0f);
compare("frame_local_geometric_stiffness_f32", result);
}
{
double[] start = new double[] {0.0, 0.0};
double[] end = new double[] {4.0, 0.0};
double[] result = Frame.frameGlobalGeometricStiffness(2.0, start, end);
compare("frame_global_geometric_stiffness", result);
}
{
float[] start = new float[] {0.0f, 0.0f};
float[] end = new float[] {4.0f, 0.0f};
float[] result = Frame.frameGlobalGeometricStiffness(2.0f, start, end);
compare("frame_global_geometric_stiffness_f32", result);
}
{
double[] result = Frame.timoshenkoLocalStiffness(200.0, 80.0, 1.0, 1.0, 3.0, 4.0);
compare("timoshenko_local_stiffness", result);
}
{
float[] result = Frame.timoshenkoLocalStiffness(200.0f, 80.0f, 1.0f, 1.0f, 3.0f, 4.0f);
compare("timoshenko_local_stiffness_f32", result);
}
{
double[] start = new double[] {0.0, 0.0};
double[] end = new double[] {4.0, 0.0};
double[] result = Frame.timoshenkoGlobalStiffness(200.0, 80.0, 1.0, 1.0, 3.0, start, end);
compare("timoshenko_global_stiffness", result);
}
{
float[] start = new float[] {0.0f, 0.0f};
float[] end = new float[] {4.0f, 0.0f};
float[] result = Frame.timoshenkoGlobalStiffness(200.0f, 80.0f, 1.0f, 1.0f, 3.0f, start, end);
compare("timoshenko_global_stiffness_f32", result);
}
{
double[] result = Frame.springLocalStiffness(200.0, 1.0, 3.0, 4.0, 2.0, 3.0);
compare("spring_local_stiffness", result);
}
{
float[] result = Frame.springLocalStiffness(200.0f, 1.0f, 3.0f, 4.0f, 2.0f, 3.0f);
compare("spring_local_stiffness_f32", result);
}
{
double[] fef = new double[] {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
double[] result = Frame.springFixedEnd(200.0, 3.0, 4.0, 2.0, 3.0, fef);
compare("spring_fixed_end", result);
}
{
float[] fef = new float[] {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f};
float[] result = Frame.springFixedEnd(200.0f, 3.0f, 4.0f, 2.0f, 3.0f, fef);
compare("spring_fixed_end_f32", result);
}
{
long result = Frame.checkSlices(3L, 12L, 3L, 3L);
compare("check_slices", new long[] {result});
}
{
long result = Frame.checkSlicesF32(3L, 12L, 3L, 3L);
compare("check_slices_f32", new long[] {result});
}
{
Frame.Truss model = new Frame.Truss(new double[] {0,0,4,0}, new Frame.Bar[] {new Frame.Bar(0,1,200,2)}, new Frame.Support[] {new Frame.Support(0,new int[] {1,1,1},new double[3]),new Frame.Support(1,new int[] {0,1,0},new double[3])},new Frame.NodalLoad[] {new Frame.NodalLoad(1,new double[] {-1,-2,0})});
Frame.trussCheck(model);
compare("truss_check");
}
{
Frame.FrameModel model = new Frame.FrameModel(new double[] {0,0,4,0},new Frame.Member[] {new Frame.Member(0,1,200,2,3,0)},new Frame.Support[] {new Frame.Support(0,new int[] {1,1,1},new double[3])},new Frame.NodalLoad[] {new Frame.NodalLoad(1,new double[] {-1,-2,0})},new Frame.MemberLoad[] {new Frame.MemberLoad(0,new double[] {0,1,0,0,1,0})});
Frame.frameCheck(model);
compare("frame_check");
}
{
Frame.Truss model = new Frame.Truss(new double[] {0,0,4,0}, new Frame.Bar[] {new Frame.Bar(0,1,200,2)}, new Frame.Support[] {new Frame.Support(0,new int[] {1,1,1},new double[3]),new Frame.Support(1,new int[] {0,1,0},new double[3])},new Frame.NodalLoad[] {new Frame.NodalLoad(1,new double[] {-1,-2,0})});
double[] work = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] disp = new double[] {0.0, 0.0, 0.0, 0.0};
double[] react = new double[] {0.0, 0.0, 0.0, 0.0};
Frame.trussSolve(model, work, 20L, disp, 4L, react, 4L);
compare("truss_solve", disp, react);
}
{
Frame.Truss model = new Frame.Truss(new double[] {0,0,4,0}, new Frame.Bar[] {new Frame.Bar(0,1,200,2)}, new Frame.Support[] {new Frame.Support(0,new int[] {1,1,1},new double[3]),new Frame.Support(1,new int[] {0,1,0},new double[3])},new Frame.NodalLoad[] {new Frame.NodalLoad(1,new double[] {-1,-2,0})});
double[] disp = new double[] {0.0, 0.0, 0.0, 0.0};
double[] out = new double[] {0.0};
Frame.barForces(model, disp, 4L, out, 1L);
compare("bar_forces", out);
}
{
Frame.FrameModel model = new Frame.FrameModel(new double[] {0,0,4,0},new Frame.Member[] {new Frame.Member(0,1,200,2,3,0)},new Frame.Support[] {new Frame.Support(0,new int[] {1,1,1},new double[3])},new Frame.NodalLoad[] {new Frame.NodalLoad(1,new double[] {-1,-2,0})},new Frame.MemberLoad[] {new Frame.MemberLoad(0,new double[] {0,1,0,0,1,0})});
double[] work = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] disp = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] react = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
Frame.frameSolve(model, work, 42L, disp, 6L, react, 6L);
compare("frame_solve", disp, react);
}
{
Frame.FrameModel model = new Frame.FrameModel(new double[] {0,0,4,0},new Frame.Member[] {new Frame.Member(0,1,200,2,3,0)},new Frame.Support[] {new Frame.Support(0,new int[] {1,1,1},new double[3])},new Frame.NodalLoad[] {new Frame.NodalLoad(1,new double[] {-1,-2,0})},new Frame.MemberLoad[] {new Frame.MemberLoad(0,new double[] {0,1,0,0,1,0})});
double[] disp = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] out = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
Frame.memberEndForces(model, disp, 6L, out, 1L);
compare("member_end_forces", out);
}
{
Frame.FrameModel model = new Frame.FrameModel(new double[] {0,0,4,0},new Frame.Member[] {new Frame.Member(0,1,200,2,3,0)},new Frame.Support[] {new Frame.Support(0,new int[] {1,1,1},new double[3])},new Frame.NodalLoad[] {new Frame.NodalLoad(1,new double[] {-1,-2,0})},new Frame.MemberLoad[] {new Frame.MemberLoad(0,new double[] {0,1,0,0,1,0})});
double[] axial = new double[] {0.0};
double[] work = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] disp = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] react = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
Frame.frameSolveWithAxial(model, axial, 1L, work, 42L, disp, 6L, react, 6L);
compare("frame_solve_with_axial", disp, react);
}
{
Frame.FrameModel model = new Frame.FrameModel(new double[] {0,0,4,0},new Frame.Member[] {new Frame.Member(0,1,200,2,3,0)},new Frame.Support[] {new Frame.Support(0,new int[] {1,1,1},new double[3])},new Frame.NodalLoad[] {new Frame.NodalLoad(1,new double[] {-1,-2,0})},new Frame.MemberLoad[] {new Frame.MemberLoad(0,new double[] {0,1,0,0,1,0})});
double[] prescribed = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] work = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] disp = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] react = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
Frame.frameSolvePrescribed(model, prescribed, 6L, work, 42L, disp, 6L, react, 6L);
compare("frame_solve_prescribed", disp, react);
}
{
Frame.Truss model = new Frame.Truss(new double[] {0,0,4,0}, new Frame.Bar[] {new Frame.Bar(0,1,200,2)}, new Frame.Support[] {new Frame.Support(0,new int[] {1,1,1},new double[3]),new Frame.Support(1,new int[] {0,1,0},new double[3])},new Frame.NodalLoad[] {new Frame.NodalLoad(1,new double[] {-1,-2,0})});
double[] strain = new double[] {0.01};
double[] prescribed = new double[] {0.0, 0.0, 0.0, 0.0};
double[] work = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] disp = new double[] {0.0, 0.0, 0.0, 0.0};
double[] react = new double[] {0.0, 0.0, 0.0, 0.0};
Frame.trussSolveImposed(model, strain, 1L, prescribed, 4L, work, 20L, disp, 4L, react, 4L);
compare("truss_solve_imposed", disp, react);
}
{
Frame.Truss model = new Frame.Truss(new double[] {0,0,4,0}, new Frame.Bar[] {new Frame.Bar(0,1,200,2)}, new Frame.Support[] {new Frame.Support(0,new int[] {1,1,1},new double[3]),new Frame.Support(1,new int[] {0,1,0},new double[3])},new Frame.NodalLoad[] {new Frame.NodalLoad(1,new double[] {-1,-2,0})});
double[] strain = new double[] {0.01};
double[] disp = new double[] {0.0, 0.0, 0.0, 0.0};
double[] out = new double[] {0.0};
Frame.barForcesImposed(model, strain, 1L, disp, 4L, out, 1L);
compare("bar_forces_imposed", out);
}
{
Frame.TrussF32 model = new Frame.TrussF32(new float[] {0,0,4,0}, new Frame.BarF32[] {new Frame.BarF32(0,1,200,2)}, new Frame.SupportF32[] {new Frame.SupportF32(0,new int[] {1,1,1},new float[3]),new Frame.SupportF32(1,new int[] {0,1,0},new float[3])},new Frame.NodalLoadF32[] {new Frame.NodalLoadF32(1,new float[] {-1,-2,0})});
Frame.trussCheck(model);
compare("truss_check_f32");
}
{
Frame.FrameF32 model = new Frame.FrameF32(new float[] {0,0,4,0},new Frame.MemberF32[] {new Frame.MemberF32(0,1,200,2,3,0)},new Frame.SupportF32[] {new Frame.SupportF32(0,new int[] {1,1,1},new float[3])},new Frame.NodalLoadF32[] {new Frame.NodalLoadF32(1,new float[] {-1,-2,0})},new Frame.MemberLoadF32[] {new Frame.MemberLoadF32(0,new float[] {0,1,0,0,1,0})});
Frame.frameCheck(model);
compare("frame_check_f32");
}
{
Frame.TrussF32 model = new Frame.TrussF32(new float[] {0,0,4,0}, new Frame.BarF32[] {new Frame.BarF32(0,1,200,2)}, new Frame.SupportF32[] {new Frame.SupportF32(0,new int[] {1,1,1},new float[3]),new Frame.SupportF32(1,new int[] {0,1,0},new float[3])},new Frame.NodalLoadF32[] {new Frame.NodalLoadF32(1,new float[] {-1,-2,0})});
float[] work = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] disp = new float[] {0.0f, 0.0f, 0.0f, 0.0f};
float[] react = new float[] {0.0f, 0.0f, 0.0f, 0.0f};
Frame.trussSolve(model, work, 20L, disp, 4L, react, 4L);
compare("truss_solve_f32", disp, react);
}
{
Frame.TrussF32 model = new Frame.TrussF32(new float[] {0,0,4,0}, new Frame.BarF32[] {new Frame.BarF32(0,1,200,2)}, new Frame.SupportF32[] {new Frame.SupportF32(0,new int[] {1,1,1},new float[3]),new Frame.SupportF32(1,new int[] {0,1,0},new float[3])},new Frame.NodalLoadF32[] {new Frame.NodalLoadF32(1,new float[] {-1,-2,0})});
float[] disp = new float[] {0.0f, 0.0f, 0.0f, 0.0f};
float[] out = new float[] {0.0f};
Frame.barForces(model, disp, 4L, out, 1L);
compare("bar_forces_f32", out);
}
{
Frame.FrameF32 model = new Frame.FrameF32(new float[] {0,0,4,0},new Frame.MemberF32[] {new Frame.MemberF32(0,1,200,2,3,0)},new Frame.SupportF32[] {new Frame.SupportF32(0,new int[] {1,1,1},new float[3])},new Frame.NodalLoadF32[] {new Frame.NodalLoadF32(1,new float[] {-1,-2,0})},new Frame.MemberLoadF32[] {new Frame.MemberLoadF32(0,new float[] {0,1,0,0,1,0})});
float[] work = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] disp = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] react = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
Frame.frameSolve(model, work, 42L, disp, 6L, react, 6L);
compare("frame_solve_f32", disp, react);
}
{
Frame.FrameF32 model = new Frame.FrameF32(new float[] {0,0,4,0},new Frame.MemberF32[] {new Frame.MemberF32(0,1,200,2,3,0)},new Frame.SupportF32[] {new Frame.SupportF32(0,new int[] {1,1,1},new float[3])},new Frame.NodalLoadF32[] {new Frame.NodalLoadF32(1,new float[] {-1,-2,0})},new Frame.MemberLoadF32[] {new Frame.MemberLoadF32(0,new float[] {0,1,0,0,1,0})});
float[] disp = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] out = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
Frame.memberEndForces(model, disp, 6L, out, 1L);
compare("member_end_forces_f32", out);
}
{
Frame.FrameF32 model = new Frame.FrameF32(new float[] {0,0,4,0},new Frame.MemberF32[] {new Frame.MemberF32(0,1,200,2,3,0)},new Frame.SupportF32[] {new Frame.SupportF32(0,new int[] {1,1,1},new float[3])},new Frame.NodalLoadF32[] {new Frame.NodalLoadF32(1,new float[] {-1,-2,0})},new Frame.MemberLoadF32[] {new Frame.MemberLoadF32(0,new float[] {0,1,0,0,1,0})});
float[] axial = new float[] {0.0f};
float[] work = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] disp = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] react = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
Frame.frameSolveWithAxial(model, axial, 1L, work, 42L, disp, 6L, react, 6L);
compare("frame_solve_with_axial_f32", disp, react);
}
{
Frame.FrameF32 model = new Frame.FrameF32(new float[] {0,0,4,0},new Frame.MemberF32[] {new Frame.MemberF32(0,1,200,2,3,0)},new Frame.SupportF32[] {new Frame.SupportF32(0,new int[] {1,1,1},new float[3])},new Frame.NodalLoadF32[] {new Frame.NodalLoadF32(1,new float[] {-1,-2,0})},new Frame.MemberLoadF32[] {new Frame.MemberLoadF32(0,new float[] {0,1,0,0,1,0})});
float[] prescribed = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] work = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] disp = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] react = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
Frame.frameSolvePrescribed(model, prescribed, 6L, work, 42L, disp, 6L, react, 6L);
compare("frame_solve_prescribed_f32", disp, react);
}
{
Frame.TrussF32 model = new Frame.TrussF32(new float[] {0,0,4,0}, new Frame.BarF32[] {new Frame.BarF32(0,1,200,2)}, new Frame.SupportF32[] {new Frame.SupportF32(0,new int[] {1,1,1},new float[3]),new Frame.SupportF32(1,new int[] {0,1,0},new float[3])},new Frame.NodalLoadF32[] {new Frame.NodalLoadF32(1,new float[] {-1,-2,0})});
float[] strain = new float[] {0.01f};
float[] prescribed = new float[] {0.0f, 0.0f, 0.0f, 0.0f};
float[] work = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] disp = new float[] {0.0f, 0.0f, 0.0f, 0.0f};
float[] react = new float[] {0.0f, 0.0f, 0.0f, 0.0f};
Frame.trussSolveImposed(model, strain, 1L, prescribed, 4L, work, 20L, disp, 4L, react, 4L);
compare("truss_solve_imposed_f32", disp, react);
}
{
Frame.TrussF32 model = new Frame.TrussF32(new float[] {0,0,4,0}, new Frame.BarF32[] {new Frame.BarF32(0,1,200,2)}, new Frame.SupportF32[] {new Frame.SupportF32(0,new int[] {1,1,1},new float[3]),new Frame.SupportF32(1,new int[] {0,1,0},new float[3])},new Frame.NodalLoadF32[] {new Frame.NodalLoadF32(1,new float[] {-1,-2,0})});
float[] strain = new float[] {0.01f};
float[] disp = new float[] {0.0f, 0.0f, 0.0f, 0.0f};
float[] out = new float[] {0.0f};
Frame.barForcesImposed(model, strain, 1L, disp, 4L, out, 1L);
compare("bar_forces_imposed_f32", out);
}
{
Frame.FrameModel model = new Frame.FrameModel(new double[] {0,0,4,0},new Frame.Member[] {new Frame.Member(0,1,200,2,3,0)},new Frame.Support[] {new Frame.Support(0,new int[] {1,1,1},new double[3])},new Frame.NodalLoad[] {new Frame.NodalLoad(1,new double[] {-1,-2,0})},new Frame.MemberLoad[] {new Frame.MemberLoad(0,new double[] {0,1,0,0,1,0})});
double[] axial = new double[] {0.0};
double[] work = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] disp = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double[] react = new double[] {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
long[] iterations = new long[] {0};
Frame.frameSolvePDelta(model, 20L, 0.001, axial, 1L, work, 42L, disp, 6L, react, 6L, iterations);
compare("frame_solve_p_delta", axial, disp, react, iterations);
}
{
Frame.FrameF32 model = new Frame.FrameF32(new float[] {0,0,4,0},new Frame.MemberF32[] {new Frame.MemberF32(0,1,200,2,3,0)},new Frame.SupportF32[] {new Frame.SupportF32(0,new int[] {1,1,1},new float[3])},new Frame.NodalLoadF32[] {new Frame.NodalLoadF32(1,new float[] {-1,-2,0})},new Frame.MemberLoadF32[] {new Frame.MemberLoadF32(0,new float[] {0,1,0,0,1,0})});
float[] axial = new float[] {0.0f};
float[] work = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] disp = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
float[] react = new float[] {0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
long[] iterations = new long[] {0};
Frame.frameSolvePDelta(model, 20L, 0.001f, axial, 1L, work, 42L, disp, 6L, react, 6L, iterations);
compare("frame_solve_p_delta_f32", axial, disp, react, iterations);
}
if (row != rows.size()) throw new AssertionError("reference row count");
System.out.println("C reference: " + row + " functions passed");
}
}
