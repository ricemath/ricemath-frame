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

$result = Frame::frameLocalStiffness200.0, 1.0, 3.0, 4.0);
compare("frame_local_stiffness", $result);


$result = Frame::frameLocalStiffnessF32200.0, 1.0, 3.0, 4.0);
compare("frame_local_stiffness_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::frameGlobalStiffness200.0, 1.0, 3.0, $start, $end);
compare("frame_global_stiffness", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::frameGlobalStiffnessF32200.0, 1.0, 3.0, $start, $end);
compare("frame_global_stiffness_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::trussGlobalStiffness200.0, 1.0, $start, $end);
compare("truss_global_stiffness", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::trussGlobalStiffnessF32200.0, 1.0, $start, $end);
compare("truss_global_stiffness_f32", $result);


$result = Frame::releasedLocalStiffness200.0, 1.0, 3.0, 4.0, 2);
compare("released_local_stiffness", $result);


$result = Frame::releasedLocalStiffnessF32200.0, 1.0, 3.0, 4.0, 2);
compare("released_local_stiffness_f32", $result);


$fef = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::releasedFixedEnd4.0, $fef, 2);
compare("released_fixed_end", $result);


$fef = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::releasedFixedEndF324.0, $fef, 2);
compare("released_fixed_end_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::localLoad1.0, 1.0, $start, $end);
compare("local_load", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::localLoadF321.0, 1.0, $start, $end);
compare("local_load_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::projectedLoad1.0, $start, $end);
compare("projected_load", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::projectedLoadF321.0, $start, $end);
compare("projected_load_f32", $result);


$result = Frame::fefUniform-2.0, 4.0);
compare("fef_uniform", $result);


$result = Frame::fefUniformF32-2.0, 4.0);
compare("fef_uniform_f32", $result);


$result = Frame::fefPartialUniform-2.0, 1.0, 3.0, 4.0);
compare("fef_partial_uniform", $result);


$result = Frame::fefPartialUniformF32-2.0, 1.0, 3.0, 4.0);
compare("fef_partial_uniform_f32", $result);


$result = Frame::fefPoint1.0, 1.0, 4.0);
compare("fef_point", $result);


$result = Frame::fefPointF321.0, 1.0, 4.0);
compare("fef_point_f32", $result);


$result = Frame::fefCouple1.0, 1.0, 4.0);
compare("fef_couple", $result);


$result = Frame::fefCoupleF321.0, 1.0, 4.0);
compare("fef_couple_f32", $result);


$result = Frame::fefLinear-2.0, -3.0, 1.0, 3.0, 4.0);
compare("fef_linear", $result);


$result = Frame::fefLinearF32-2.0, -3.0, 1.0, 3.0, 4.0);
compare("fef_linear_f32", $result);


$result = Frame::fefAxialUniform2.0, 4.0);
compare("fef_axial_uniform", $result);


$result = Frame::fefAxialUniformF322.0, 4.0);
compare("fef_axial_uniform_f32", $result);


$result = Frame::fefAxialPoint1.0, 1.0, 4.0);
compare("fef_axial_point", $result);


$result = Frame::fefAxialPointF321.0, 1.0, 4.0);
compare("fef_axial_point_f32", $result);


$result = Frame::fefThermal200.0, 1.0, 3.0, 0.001, 3.0, 2.0, 2.0);
compare("fef_thermal", $result);


$result = Frame::fefThermalF32200.0, 1.0, 3.0, 0.001, 3.0, 2.0, 2.0);
compare("fef_thermal_f32", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesq, -2.0, 2.0, 4.0, 2.0);
compare("section_forces", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesF32q, -2.0, 2.0, 4.0, 2.0);
compare("section_forces_f32", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflectiond, 200.0, 3.0, -2.0, 4.0, 2.0);
compare("section_deflection", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflectionF32d, 200.0, 3.0, -2.0, 4.0, 2.0);
compare("section_deflection_f32", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesPointq, 1.0, 1.0, 4.0, 2.0);
compare("section_forces_point", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesPointF32q, 1.0, 1.0, 4.0, 2.0);
compare("section_forces_point_f32", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesLinearq, -2.0, -3.0, 1.0, 3.0, 4.0, 2.0);
compare("section_forces_linear", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesLinearF32q, -2.0, -3.0, 1.0, 3.0, 4.0, 2.0);
compare("section_forces_linear_f32", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesCoupleq, 1.0, 1.0, 4.0, 2.0);
compare("section_forces_couple", $result);


$q = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::sectionForcesCoupleF32q, 1.0, 1.0, 4.0, 2.0);
compare("section_forces_couple_f32", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflectionPointd, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0);
compare("section_deflection_point", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflectionPointF32d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0);
compare("section_deflection_point_f32", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflectionCoupled, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0);
compare("section_deflection_couple", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$result = Frame::sectionDeflectionCoupleF32d, 200.0, 3.0, 1.0, 1.0, 4.0, 2.0);
compare("section_deflection_couple_f32", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$load = [-1.0, -2.0, 1.0, 3.0];
$result = Frame::sectionDeflectionLineard, 200.0, 3.0, $load, 4.0, 2.0);
compare("section_deflection_linear", $result);


$d = [0.0, 0.0, 0.0, 0.1, 0.2, 0.3];
$load = [-1.0, -2.0, 1.0, 3.0];
$result = Frame::sectionDeflectionLinearF32d, 200.0, 3.0, $load, 4.0, 2.0);
compare("section_deflection_linear_f32", $result);


$a = [4.0, 1.0, 1.0, 3.0];
$b = [1.0, 2.0];
Frame::ldltSolvea, 4, $b, 2);
compare("ldlt_solve", $a, $b);


$a = [4.0, 1.0, 1.0, 3.0];
$b = [1.0, 2.0];
Frame::ldltSolveF32a, 4, $b, 2);
compare("ldlt_solve_f32", $a, $b);


$start = [0.0, 0.0, 0.0];
$end = [4.0, 0.0, 0.0];
$up = [0.0, 0.0, 1.0];
$result = Frame::frame3dRotationstart, $end, $up);
compare("frame3d_rotation", $result);


$result = Frame::frame3dLocalStiffness200.0, 80.0, 2.0, 3.0, 4.0, 1.0, 4.0);
compare("frame3d_local_stiffness", $result);


$start = [0.0, 0.0, 0.0];
$end = [4.0, 0.0, 0.0];
$up = [0.0, 0.0, 1.0];
$result = Frame::frame3dGlobalStiffness200.0, 80.0, 2.0, 3.0, 4.0, 1.0, $start, $end, $up);
compare("frame3d_global_stiffness", $result);


$result = Frame::frame3dAmplifyPDeltaAf2.0, 1.0, 10.0);
compare("frame3d_amplify_p_delta_af", [$result]);


$cases = [1.0, 2.0, 3.0, 4.0];
$factors = [2.0, 3.0];
$out = [0.0, 0.0];
Frame::frame3dCombinecases, $factors, 2, 2, $out);
compare("frame3d_combine", $out);


$start = [0.0, 0.0, 0.0];
$end = [4.0, 0.0, 0.0];
$up = [0.0, 0.0, 1.0];
$result = Frame::frame3dRotationF32start, $end, $up);
compare("frame3d_rotation_f32", $result);


$result = Frame::frame3dLocalStiffnessF32200.0, 80.0, 2.0, 3.0, 4.0, 1.0, 4.0);
compare("frame3d_local_stiffness_f32", $result);


$start = [0.0, 0.0, 0.0];
$end = [4.0, 0.0, 0.0];
$up = [0.0, 0.0, 1.0];
$result = Frame::frame3dGlobalStiffnessF32200.0, 80.0, 2.0, 3.0, 4.0, 1.0, $start, $end, $up);
compare("frame3d_global_stiffness_f32", $result);


$result = Frame::frame3dAmplifyPDeltaAfF322.0, 1.0, 10.0);
compare("frame3d_amplify_p_delta_af_f32", [$result]);


$cases = [1.0, 2.0, 3.0, 4.0];
$factors = [2.0, 3.0];
$out = [0.0, 0.0];
Frame::frame3dCombineF32cases, $factors, 2, 2, $out);
compare("frame3d_combine_f32", $out);


$result = Frame::inclinedRotation0.6, 0.8);
compare("inclined_rotation", $result);


$k = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
$f = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
Frame::inclinedRestraink, 36, $f, 6, 1, 0.6, 0.8);
compare("inclined_restrain", $k, $f);


$v = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
Frame::inclinedRestorev, 6, 1, 0.6, 0.8);
compare("inclined_restore", $v);


$a = [4.0, 1.0, 1.0, 3.0];
$result = Frame::halfBandwidtha, 4, 2);
compare("half_bandwidth", [$result]);


$a = [4.0, 1.0, 1.0, 3.0];
$band = [4.0, 0.0, 3.0, 1.0];
Frame::bandFromDensea, 4, 2, 1, $band, 4);
compare("band_from_dense", $band);


$band = [4.0, 0.0, 3.0, 1.0];
$b = [1.0, 2.0];
Frame::bandLdltSolveband, 4, 1, $b, 2);
compare("band_ldlt_solve", $band, $b);


$result = Frame::inclinedRotationF320.6, 0.8);
compare("inclined_rotation_f32", $result);


$k = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
$f = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
Frame::inclinedRestrainF32k, 36, $f, 6, 1, 0.6, 0.8);
compare("inclined_restrain_f32", $k, $f);


$v = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
Frame::inclinedRestoreF32v, 6, 1, 0.6, 0.8);
compare("inclined_restore_f32", $v);


$a = [4.0, 1.0, 1.0, 3.0];
$result = Frame::halfBandwidthF32a, 4, 2);
compare("half_bandwidth_f32", [$result]);


$a = [4.0, 1.0, 1.0, 3.0];
$band = [4.0, 0.0, 3.0, 1.0];
Frame::bandFromDenseF32a, 4, 2, 1, $band, 4);
compare("band_from_dense_f32", $band);


$band = [4.0, 0.0, 3.0, 1.0];
$b = [1.0, 2.0];
Frame::bandLdltSolveF32band, 4, 1, $b, 2);
compare("band_ldlt_solve_f32", $band, $b);


$result = Frame::workLen2);
compare("work_len", [$result]);


$result = Frame::frameLocalGeometricStiffness2.0, 4.0);
compare("frame_local_geometric_stiffness", $result);


$result = Frame::frameLocalGeometricStiffnessF322.0, 4.0);
compare("frame_local_geometric_stiffness_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::frameGlobalGeometricStiffness2.0, $start, $end);
compare("frame_global_geometric_stiffness", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::frameGlobalGeometricStiffnessF322.0, $start, $end);
compare("frame_global_geometric_stiffness_f32", $result);


$result = Frame::timoshenkoLocalStiffness200.0, 80.0, 1.0, 1.0, 3.0, 4.0);
compare("timoshenko_local_stiffness", $result);


$result = Frame::timoshenkoLocalStiffnessF32200.0, 80.0, 1.0, 1.0, 3.0, 4.0);
compare("timoshenko_local_stiffness_f32", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::timoshenkoGlobalStiffness200.0, 80.0, 1.0, 1.0, 3.0, $start, $end);
compare("timoshenko_global_stiffness", $result);


$start = [0.0, 0.0];
$end = [4.0, 0.0];
$result = Frame::timoshenkoGlobalStiffnessF32200.0, 80.0, 1.0, 1.0, 3.0, $start, $end);
compare("timoshenko_global_stiffness_f32", $result);


$result = Frame::springLocalStiffness200.0, 1.0, 3.0, 4.0, 2.0, 3.0);
compare("spring_local_stiffness", $result);


$result = Frame::springLocalStiffnessF32200.0, 1.0, 3.0, 4.0, 2.0, 3.0);
compare("spring_local_stiffness_f32", $result);


$fef = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::springFixedEnd200.0, 3.0, 4.0, 2.0, 3.0, $fef);
compare("spring_fixed_end", $result);


$fef = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
$result = Frame::springFixedEndF32200.0, 3.0, 4.0, 2.0, 3.0, $fef);
compare("spring_fixed_end_f32", $result);


$result = Frame::checkSlices3, 12, 3, 3);
compare("check_slices", [$result]);


$result = Frame::checkSlicesF323, 12, 3, 3);
compare("check_slices_f32", [$result]);


$model = new Truss([0,0,4,0], [new Bar(0,1,200,2)], [new Support(0,[1,1,0],array_fill(0, 3, 0.0)),new Support(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])]);
Frame::trussCheckmodel);
compare("truss_check");


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
Frame::frameCheckmodel);
compare("frame_check");


$model = new Truss([0,0,4,0], [new Bar(0,1,200,2)], [new Support(0,[1,1,0],array_fill(0, 3, 0.0)),new Support(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])]);
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0];
Frame::trussSolvemodel, $work, 20, $disp, 4, $react, 4);
compare("truss_solve", $disp, $react);


$model = new Truss([0,0,4,0], [new Bar(0,1,200,2)], [new Support(0,[1,1,0],array_fill(0, 3, 0.0)),new Support(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])]);
$disp = [0.0, 0.0, 0.0, 0.0];
$out = [0.0];
Frame::barForcesmodel, $disp, 4, $out, 1);
compare("bar_forces", $out);


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolvemodel, $work, 42, $disp, 6, $react, 6);
compare("frame_solve", $disp, $react);


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$out = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::memberEndForcesmodel, $disp, 6, $out, 1);
compare("member_end_forces", $out);


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
$axial = [0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolveWithAxialmodel, $axial, 1, $work, 42, $disp, 6, $react, 6);
compare("frame_solve_with_axial", $disp, $react);


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
$prescribed = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolvePrescribedmodel, $prescribed, 6, $work, 42, $disp, 6, $react, 6);
compare("frame_solve_prescribed", $disp, $react);


$model = new Truss([0,0,4,0], [new Bar(0,1,200,2)], [new Support(0,[1,1,0],array_fill(0, 3, 0.0)),new Support(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])]);
$strain = [0.01];
$prescribed = [0.0, 0.0, 0.0, 0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0];
Frame::trussSolveImposedmodel, $strain, 1, $prescribed, 4, $work, 20, $disp, 4, $react, 4);
compare("truss_solve_imposed", $disp, $react);


$model = new Truss([0,0,4,0], [new Bar(0,1,200,2)], [new Support(0,[1,1,0],array_fill(0, 3, 0.0)),new Support(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])]);
$strain = [0.01];
$disp = [0.0, 0.0, 0.0, 0.0];
$out = [0.0];
Frame::barForcesImposedmodel, $strain, 1, $disp, 4, $out, 1);
compare("bar_forces_imposed", $out);


$model = new TrussF32([0,0,4,0], [new BarF32(0,1,200,2)], [new SupportF32(0,[1,1,0],array_fill(0, 3, 0.0)),new SupportF32(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])]);
Frame::trussCheckF32model);
compare("truss_check_f32");


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
Frame::frameCheckF32model);
compare("frame_check_f32");


$model = new TrussF32([0,0,4,0], [new BarF32(0,1,200,2)], [new SupportF32(0,[1,1,0],array_fill(0, 3, 0.0)),new SupportF32(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])]);
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0];
Frame::trussSolveF32model, $work, 20, $disp, 4, $react, 4);
compare("truss_solve_f32", $disp, $react);


$model = new TrussF32([0,0,4,0], [new BarF32(0,1,200,2)], [new SupportF32(0,[1,1,0],array_fill(0, 3, 0.0)),new SupportF32(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])]);
$disp = [0.0, 0.0, 0.0, 0.0];
$out = [0.0];
Frame::barForcesF32model, $disp, 4, $out, 1);
compare("bar_forces_f32", $out);


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolveF32model, $work, 42, $disp, 6, $react, 6);
compare("frame_solve_f32", $disp, $react);


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$out = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::memberEndForcesF32model, $disp, 6, $out, 1);
compare("member_end_forces_f32", $out);


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
$axial = [0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolveWithAxialF32model, $axial, 1, $work, 42, $disp, 6, $react, 6);
compare("frame_solve_with_axial_f32", $disp, $react);


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
$prescribed = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
Frame::frameSolvePrescribedF32model, $prescribed, 6, $work, 42, $disp, 6, $react, 6);
compare("frame_solve_prescribed_f32", $disp, $react);


$model = new TrussF32([0,0,4,0], [new BarF32(0,1,200,2)], [new SupportF32(0,[1,1,0],array_fill(0, 3, 0.0)),new SupportF32(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])]);
$strain = [0.01];
$prescribed = [0.0, 0.0, 0.0, 0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0];
Frame::trussSolveImposedF32model, $strain, 1, $prescribed, 4, $work, 20, $disp, 4, $react, 4);
compare("truss_solve_imposed_f32", $disp, $react);


$model = new TrussF32([0,0,4,0], [new BarF32(0,1,200,2)], [new SupportF32(0,[1,1,0],array_fill(0, 3, 0.0)),new SupportF32(1,[0,1,0],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])]);
$strain = [0.01];
$disp = [0.0, 0.0, 0.0, 0.0];
$out = [0.0];
Frame::barForcesImposedF32model, $strain, 1, $disp, 4, $out, 1);
compare("bar_forces_imposed_f32", $out);


$model = new FrameModel([0,0,4,0],[new Member(0,1,200,2,3,0)],[new Support(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoad(1,[-1,-2,0])],[new MemberLoad(0,[0,1,0,0,1,0])]);
$axial = [0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$iterations = [0];
Frame::frameSolvePDeltamodel, 20, 0.001, $axial, 1, $work, 42, $disp, 6, $react, 6, $iterations);
compare("frame_solve_p_delta", $axial, $disp, $react, $iterations);


$model = new FrameF32([0,0,4,0],[new MemberF32(0,1,200,2,3,0)],[new SupportF32(0,[1,1,1],array_fill(0, 3, 0.0))],[new NodalLoadF32(1,[-1,-2,0])],[new MemberLoadF32(0,[0,1,0,0,1,0])]);
$axial = [0.0];
$work = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$disp = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$react = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
$iterations = [0];
Frame::frameSolvePDeltaF32model, 20, 0.001, $axial, 1, $work, 42, $disp, 6, $react, 6, $iterations);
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
