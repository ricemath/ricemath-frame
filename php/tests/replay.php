<?php
declare(strict_types=1);
// DO NOT EDIT. python3 -I tools/gen_php.py writes this file.
namespace RiceMath\Frame;
require dirname(__DIR__) . '/src/bootstrap.php';

error_reporting(E_ALL);

function fail(string $message): void
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

function bits_same(float $got, float $want): bool
{
    if (is_nan($got) && is_nan($want)) {
        return true;
    }
    return pack('d', $got) === pack('d', $want);
}

/** @param list<string> $rows */
function compare(string $name, array ...$arrays): void
{
    global $rows, $row;
    if ($row >= count($rows)) {
        fail('extra call ' . $name);
    }
    $fields = explode("\t", $rows[$row]);
    $row++;
    if ($fields[0] !== $name) {
        fail('expected ' . $fields[0] . ' got ' . $name);
    }
    $k = 1;
    foreach ($arrays as $array) {
        foreach ($array as $got) {
            if ($k >= count($fields)) {
                fail('short row ' . $name);
            }
            $want = (float) $fields[$k];
            $k++;
            if (!bits_same((float) $got, $want)) {
                fail($name . ' got ' . (float) $got . ' want ' . $want);
            }
        }
    }
    if ($k !== count($fields)) {
        fail('output count ' . $name);
    }
}

$path = $argv[1] ?? '';
if ($path === '' || !is_file($path)) {
    fail('replay needs the reference file');
}
$rows = file($path, FILE_IGNORE_NEW_LINES);
if ($rows === false || $rows === []) {
    fail('the reference file is empty');
}
$row = 0;

$result = Frame::frameLocalStiffness(200.0, 1.0, 3.0, 4.0);
compare("frame_local_stiffness", $result);


$result = Frame::frameLocalStiffnessF32(200.0, 1.0, 3.0, 4.0);
compare("frame_local_stiffness_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::frameGlobalStiffness(200.0, 1.0, 3.0, $start, $end);
compare("frame_global_stiffness", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::frameGlobalStiffnessF32(200.0, 1.0, 3.0, $start, $end);
compare("frame_global_stiffness_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::trussGlobalStiffness(200.0, 1.0, $start, $end);
compare("truss_global_stiffness", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::trussGlobalStiffnessF32(200.0, 1.0, $start, $end);
compare("truss_global_stiffness_f32", $result);


$result = Frame::releasedLocalStiffness(200.0, 1.0, 3.0, 4.0, 2);
compare("released_local_stiffness", $result);


$result = Frame::releasedLocalStiffnessF32(200.0, 1.0, 3.0, 4.0, 2);
compare("released_local_stiffness_f32", $result);


$fef = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::releasedFixedEnd(4.0, $fef, 2);
compare("released_fixed_end", $result);


$fef = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::releasedFixedEndF32(4.0, $fef, 2);
compare("released_fixed_end_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::localLoad(1.0, 1.0, $start, $end);
compare("local_load", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::localLoadF32(1.0, 1.0, $start, $end);
compare("local_load_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::projectedLoad(1.0, $start, $end);
compare("projected_load", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::projectedLoadF32(1.0, $start, $end);
compare("projected_load_f32", $result);


$result = Frame::fefUniform(-2.0, 4.0);
compare("fef_uniform", $result);


$result = Frame::fefUniformF32(-2.0, 4.0);
compare("fef_uniform_f32", $result);


$result = Frame::fefPartialUniform(-2.0, 1.0, 3.0, 4.0);
compare("fef_partial_uniform", $result);


$result = Frame::fefPartialUniformF32(-2.0, 1.0, 3.0, 4.0);
compare("fef_partial_uniform_f32", $result);


$result = Frame::fefPoint(1.0, 1.0, 4.0);
compare("fef_point", $result);


$result = Frame::fefPointF32(1.0, 1.0, 4.0);
compare("fef_point_f32", $result);


$result = Frame::fefCouple(1.0, 1.0, 4.0);
compare("fef_couple", $result);


$result = Frame::fefCoupleF32(1.0, 1.0, 4.0);
compare("fef_couple_f32", $result);


$result = Frame::fefLinear(-2.0, -3.0, 1.0, 3.0, 4.0);
compare("fef_linear", $result);


$result = Frame::fefLinearF32(-2.0, -3.0, 1.0, 3.0, 4.0);
compare("fef_linear_f32", $result);


$result = Frame::fefAxialUniform(2.0, 4.0);
compare("fef_axial_uniform", $result);


$result = Frame::fefAxialUniformF32(2.0, 4.0);
compare("fef_axial_uniform_f32", $result);


$result = Frame::fefAxialPoint(1.0, 1.0, 4.0);
compare("fef_axial_point", $result);


$result = Frame::fefAxialPointF32(1.0, 1.0, 4.0);
compare("fef_axial_point_f32", $result);


$result = Frame::fefThermal(200.0, 1.0, 3.0, 0.001, 3.0, 2.0, 2.0);
compare("fef_thermal", $result);


$result = Frame::fefThermalF32(200.0, 1.0, 3.0, 0.001, 3.0, 2.0, 2.0);
compare("fef_thermal_f32", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForces($q, -2.0, 2.0, 4.0, 2.0);
compare("section_forces", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesF32($q, -2.0, 2.0, 4.0, 2.0);
compare("section_forces_f32", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflection($d, 200.0, 3.0, -2.0, 4.0, 2.0);
compare("section_deflection", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflectionF32($d, 200.0, 3.0, -2.0, 4.0, 2.0);
compare("section_deflection_f32", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesPoint($q, 1.0, 1.0, 4.0, 2.0);
compare("section_forces_point", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesPointF32($q, 1.0, 1.0, 4.0, 2.0);
compare("section_forces_point_f32", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesLinear($q, -2.0, -3.0, 1.0, 3.0, 4.0, 2.0);
compare("section_forces_linear", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesLinearF32($q, -2.0, -3.0, 1.0, 3.0, 4.0, 2.0);
compare("section_forces_linear_f32", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesCouple($q, 1.0, 1.0, 4.0, 2.0);
compare("section_forces_couple", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesCoupleF32($q, 1.0, 1.0, 4.0, 2.0);
compare("section_forces_couple_f32", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflectionPoint($d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0);
compare("section_deflection_point", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflectionPointF32($d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0);
compare("section_deflection_point_f32", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflectionCouple($d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0);
compare("section_deflection_couple", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflectionCoupleF32($d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0);
compare("section_deflection_couple_f32", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$load = [-1.0, -2.0, 1.0, 3.0];
$result = Frame::sectionDeflectionLinear($d, 200.0, 3.0, $load, 4.0, 2.0);
compare("section_deflection_linear", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$load = [-1.0, -2.0, 1.0, 3.0];
$result = Frame::sectionDeflectionLinearF32($d, 200.0, 3.0, $load, 4.0, 2.0);
compare("section_deflection_linear_f32", $result);


$a = [4.0, 1.0, 1.0, 3.0];
$b = [1.0, 2.0];
Frame::ldltSolve($a, 4, $b, 2);
compare("ldlt_solve", $a, $b);


$a = [4.0, 1.0, 1.0, 3.0];
$b = [1.0, 2.0];
Frame::ldltSolveF32($a, 4, $b, 2);
compare("ldlt_solve_f32", $a, $b);


$start = [0.0, 0.0, 0.0];
$end = [4.0, 0.0, 0.0];
$up = [0.0, 0.0, 1.0];
$result = Frame::frame3dRotation($start, $end, $up);
compare("frame3d_rotation", $result);


$result = Frame::frame3dLocalStiffness(200.0, 80.0, 2.0, 3.0, 4.0, 1.0, 4.0);
compare("frame3d_local_stiffness", $result);


$start = [0.0, 0.0, 0.0];
$end = [4.0, 0.0, 0.0];
$up = [0.0, 0.0, 1.0];
$result = Frame::frame3dGlobalStiffness(200.0, 80.0, 2.0, 3.0, 4.0, 1.0, $start, $end, $up);
compare("frame3d_global_stiffness", $result);


$result = Frame::frame3dAmplifyPDeltaAf(2.0, 1.0, 10.0);
compare("frame3d_amplify_p_delta_af", [$result]);


$cases = [1.0, 2.0, 3.0, 4.0];
$factors = [2.0, 3.0];
$out = [0.0, 0.0];
Frame::frame3dCombine($cases, $factors, 2, 2, $out);
compare("frame3d_combine", $out);


$start = [0.0, 0.0, 0.0];
$end = [4.0, 0.0, 0.0];
$up = [0.0, 0.0, 1.0];
$result = Frame::frame3dRotationF32($start, $end, $up);
compare("frame3d_rotation_f32", $result);


$result = Frame::frame3dLocalStiffnessF32(200.0, 80.0, 2.0, 3.0, 4.0, 1.0, 4.0);
compare("frame3d_local_stiffness_f32", $result);


$start = [0.0, 0.0, 0.0];
$end = [4.0, 0.0, 0.0];
$up = [0.0, 0.0, 1.0];
$result = Frame::frame3dGlobalStiffnessF32(200.0, 80.0, 2.0, 3.0, 4.0, 1.0, $start, $end, $up);
compare("frame3d_global_stiffness_f32", $result);


$result = Frame::frame3dAmplifyPDeltaAfF32(2.0, 1.0, 10.0);
compare("frame3d_amplify_p_delta_af_f32", [$result]);


$cases = [1.0, 2.0, 3.0, 4.0];
$factors = [2.0, 3.0];
$out = [0.0, 0.0];
Frame::frame3dCombineF32($cases, $factors, 2, 2, $out);
compare("frame3d_combine_f32", $out);


$result = Frame::inclinedRotation(0.6, 0.8);
compare("inclined_rotation", $result);


$k = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
$f = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
Frame::inclinedRestrain($k, 36, $f, 6, 1, 0.6, 0.8);
compare("inclined_restrain", $k, $f);


$v = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
Frame::inclinedRestore($v, 6, 1, 0.6, 0.8);
compare("inclined_restore", $v);


$a = [4.0, 1.0, 1.0, 3.0];
$result = Frame::halfBandwidth($a, 4, 2);
compare("half_bandwidth", [$result]);


$a = [4.0, 1.0, 1.0, 3.0];
$band = [4.0, 0.0, 3.0, 1.0];
Frame::bandFromDense($a, 4, 2, 1, $band, 4);
compare("band_from_dense", $band);


$band = [4.0, 0.0, 3.0, 1.0];
$b = [1.0, 2.0];
Frame::bandLdltSolve($band, 4, 1, $b, 2);
compare("band_ldlt_solve", $band, $b);


$result = Frame::inclinedRotationF32(0.6, 0.8);
compare("inclined_rotation_f32", $result);


$k = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
$f = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
Frame::inclinedRestrainF32($k, 36, $f, 6, 1, 0.6, 0.8);
compare("inclined_restrain_f32", $k, $f);


$v = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
Frame::inclinedRestoreF32($v, 6, 1, 0.6, 0.8);
compare("inclined_restore_f32", $v);


$a = [4.0, 1.0, 1.0, 3.0];
$result = Frame::halfBandwidthF32($a, 4, 2);
compare("half_bandwidth_f32", [$result]);


$a = [4.0, 1.0, 1.0, 3.0];
$band = [4.0, 0.0, 3.0, 1.0];
Frame::bandFromDenseF32($a, 4, 2, 1, $band, 4);
compare("band_from_dense_f32", $band);


$band = [4.0, 0.0, 3.0, 1.0];
$b = [1.0, 2.0];
Frame::bandLdltSolveF32($band, 4, 1, $b, 2);
compare("band_ldlt_solve_f32", $band, $b);


$result = Frame::workLen(2);
compare("work_len", [$result]);


$result = Frame::frameLocalGeometricStiffness(2.0, 4.0);
compare("frame_local_geometric_stiffness", $result);


$result = Frame::frameLocalGeometricStiffnessF32(2.0, 4.0);
compare("frame_local_geometric_stiffness_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::frameGlobalGeometricStiffness(2.0, $start, $end);
compare("frame_global_geometric_stiffness", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::frameGlobalGeometricStiffnessF32(2.0, $start, $end);
compare("frame_global_geometric_stiffness_f32", $result);


$result = Frame::timoshenkoLocalStiffness(200.0, 80.0, 1.0, 1.0, 3.0, 4.0);
compare("timoshenko_local_stiffness", $result);


$result = Frame::timoshenkoLocalStiffnessF32(200.0, 80.0, 1.0, 1.0, 3.0, 4.0);
compare("timoshenko_local_stiffness_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::timoshenkoGlobalStiffness(200.0, 80.0, 1.0, 1.0, 3.0, $start, $end);
compare("timoshenko_global_stiffness", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::timoshenkoGlobalStiffnessF32(200.0, 80.0, 1.0, 1.0, 3.0, $start, $end);
compare("timoshenko_global_stiffness_f32", $result);


$result = Frame::springLocalStiffness(200.0, 1.0, 3.0, 4.0, 2.0, 3.0);
compare("spring_local_stiffness", $result);


$result = Frame::springLocalStiffnessF32(200.0, 1.0, 3.0, 4.0, 2.0, 3.0);
compare("spring_local_stiffness_f32", $result);


$fef = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::springFixedEnd(200.0, 3.0, 4.0, 2.0, 3.0, $fef);
compare("spring_fixed_end", $result);


$fef = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::springFixedEndF32(200.0, 3.0, 4.0, 2.0, 3.0, $fef);
compare("spring_fixed_end_f32", $result);


$result = Frame::checkSlices(3, 12, 3, 3);
compare("check_slices", [$result]);


$result = Frame::checkSlicesF32(3, 12, 3, 3);
compare("check_slices_f32", [$result]);


$model = new Truss([0,0,4,0], [new Bar(0,1,200,2)], [new Support(0,[1,1,0],array_fill(0, 3, 0.0)),new Support(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])]);
Frame::trussCheck($model);
compare("truss_check");


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
Frame::frameCheck($model);
compare("frame_check");


$model = new Truss([0,0,4,0], [new Bar(0,1,200,2)], [new Support(0,[1,1,0],array_fill(0, 3, 0.0)),new Support(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])]);
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0];
Frame::trussSolve($model, $work, 20, $disp, 4, $react, 4);
compare("truss_solve", $disp, $react);


$model = new Truss([0,0,4,0], [new Bar(0,1,200,2)], [new Support(0,[1,1,0],array_fill(0, 3, 0.0)),new Support(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])]);
$disp = [0.0, 0.0, 0.0, 0.0];
$out = [0.0];
Frame::barForces($model, $disp, 4, $out, 1);
compare("bar_forces", $out);


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolve($model, $work, 42, $disp, 6, $react, 6);
compare("frame_solve", $disp, $react);


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$out = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::memberEndForces($model, $disp, 6, $out, 1);
compare("member_end_forces", $out);


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
$axial = [0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolveWithAxial($model, $axial, 1, $work, 42, $disp, 6, $react, 6);
compare("frame_solve_with_axial", $disp, $react);


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
$prescribed = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolvePrescribed($model, $prescribed, 6, $work, 42, $disp, 6, $react, 6);
compare("frame_solve_prescribed", $disp, $react);


$model = new Truss([0,0,4,0], [new Bar(0,1,200,2)], [new Support(0,[1,1,0],array_fill(0, 3, 0.0)),new Support(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])]);
$strain = [0.01];
$prescribed = [0.0, 0.0, 0.0, 0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0];
Frame::trussSolveImposed($model, $strain, 1, $prescribed, 4, $work, 20, $disp, 4, $react, 4);
compare("truss_solve_imposed", $disp, $react);


$model = new Truss([0,0,4,0], [new Bar(0,1,200,2)], [new Support(0,[1,1,0],array_fill(0, 3, 0.0)),new Support(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])]);
$strain = [0.01];
$disp = [0.0, 0.0, 0.0, 0.0];
$out = [0.0];
Frame::barForcesImposed($model, $strain, 1, $disp, 4, $out, 1);
compare("bar_forces_imposed", $out);


$model = new TrussF32([0,0,4,0], [new BarF32(0,1,200,2)], [new SupportF32(0,[1,1,0],array_fill(0, 3, 0.0)),new SupportF32(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])]);
Frame::trussCheckF32($model);
compare("truss_check_f32");


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
Frame::frameCheckF32($model);
compare("frame_check_f32");


$model = new TrussF32([0,0,4,0], [new BarF32(0,1,200,2)], [new SupportF32(0,[1,1,0],array_fill(0, 3, 0.0)),new SupportF32(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])]);
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0];
Frame::trussSolveF32($model, $work, 20, $disp, 4, $react, 4);
compare("truss_solve_f32", $disp, $react);


$model = new TrussF32([0,0,4,0], [new BarF32(0,1,200,2)], [new SupportF32(0,[1,1,0],array_fill(0, 3, 0.0)),new SupportF32(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])]);
$disp = [0.0, 0.0, 0.0, 0.0];
$out = [0.0];
Frame::barForcesF32($model, $disp, 4, $out, 1);
compare("bar_forces_f32", $out);


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolveF32($model, $work, 42, $disp, 6, $react, 6);
compare("frame_solve_f32", $disp, $react);


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$out = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::memberEndForcesF32($model, $disp, 6, $out, 1);
compare("member_end_forces_f32", $out);


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
$axial = [0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolveWithAxialF32($model, $axial, 1, $work, 42, $disp, 6, $react, 6);
compare("frame_solve_with_axial_f32", $disp, $react);


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
$prescribed = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolvePrescribedF32($model, $prescribed, 6, $work, 42, $disp, 6, $react, 6);
compare("frame_solve_prescribed_f32", $disp, $react);


$model = new TrussF32([0,0,4,0], [new BarF32(0,1,200,2)], [new SupportF32(0,[1,1,0],array_fill(0, 3, 0.0)),new SupportF32(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])]);
$strain = [0.01];
$prescribed = [0.0, 0.0, 0.0, 0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0];
Frame::trussSolveImposedF32($model, $strain, 1, $prescribed, 4, $work, 20, $disp, 4, $react, 4);
compare("truss_solve_imposed_f32", $disp, $react);


$model = new TrussF32([0,0,4,0], [new BarF32(0,1,200,2)], [new SupportF32(0,[1,1,0],array_fill(0, 3, 0.0)),new SupportF32(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])]);
$strain = [0.01];
$disp = [0.0, 0.0, 0.0, 0.0];
$out = [0.0];
Frame::barForcesImposedF32($model, $strain, 1, $disp, 4, $out, 1);
compare("bar_forces_imposed_f32", $out);


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
$axial = [0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$iterations = [0];
Frame::frameSolvePDelta($model, 20, 0.001, $axial, 1, $work, 42, $disp, 6, $react, 6, $iterations);
compare("frame_solve_p_delta", $axial, $disp, $react, $iterations);


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
$axial = [0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$iterations = [0];
Frame::frameSolvePDeltaF32($model, 20, 0.001, $axial, 1, $work, 42, $disp, 6, $react, 6, $iterations);
compare("frame_solve_p_delta_f32", $axial, $disp, $react, $iterations);

if ($row !== count($rows)) {
    fail('reference row count');
}
$seen = [];
foreach ($rows as $line) {
    $seen[explode("\t", $line)[0]] = true;
}
$header = '';
foreach (['capi/include/ricemath_frame.h', 'capi/include/ricemath_frame_uncertain.h'] as $file) {
    $header .= (string) file_get_contents(dirname(__DIR__, 2) . '/' . $file);
}
preg_match_all('/\brm_frame_[A-Za-z0-9_]+(?=\s*\()/', $header, $found);
$names = array_values(array_unique($found[0]));
if ($names === []) {
    fail('the headers list no functions');
}
foreach ($names as $name) {
    $short = substr($name, strlen('rm_frame_'));
    if (!isset($seen[$short])) {
        $reason = 'the Java reference program does not record this function';
        echo 'no replay data: ' . $name . ': ' . $reason . "\n";
    }
}
echo 'replay ' . $row . " functions\n";
