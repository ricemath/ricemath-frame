<?php
declare(strict_types=1);
// DO NOT EDIT. python3 -I tools/gen_php.py writes this file.
namespace RiceMath\Frame;

final class Frame
{
    private function __construct()
    {
    }

    /** Call rm_frame_error_kind. */
    public static function errorKind(int $code): int
    {
        return Library::open()->rm_frame_error_kind($code);
    }
    /** Call rm_frame_error_kind_name. */
    public static function errorKindName(int $code): string
    {
        return Library::open()->rm_frame_error_kind_name($code);
    }
    /** Call rm_frame_version. */
    public static function version(): string
    {
        return Library::open()->rm_frame_version();
    }
    /** Call rm_frame_frame_local_stiffness. */
    public static function frameLocalStiffness(float $e, float $a, float $i, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_stiffness($e, $a, $i, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_frame_local_stiffness_f32. */
    public static function frameLocalStiffnessF32(float $e, float $a, float $i, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_stiffness_f32($e, $a, $i, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_frame_global_stiffness. */
    public static function frameGlobalStiffness(float $e, float $a, float $i, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'double');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'double');
        $cOut = $ffi->new('double[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_stiffness($e, $a, $i, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_frame_global_stiffness_f32. */
    public static function frameGlobalStiffnessF32(float $e, float $a, float $i, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'float');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'float');
        $cOut = $ffi->new('float[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_stiffness_f32($e, $a, $i, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_truss_global_stiffness. */
    public static function trussGlobalStiffness(float $e, float $a, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'double');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'double');
        $cOut = $ffi->new('double[16]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_global_stiffness($e, $a, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 16);
    }
    /** Call rm_frame_truss_global_stiffness_f32. */
    public static function trussGlobalStiffnessF32(float $e, float $a, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'float');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'float');
        $cOut = $ffi->new('float[16]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_global_stiffness_f32($e, $a, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 16);
    }
    /** Call rm_frame_released_local_stiffness. */
    public static function releasedLocalStiffness(float $e, float $a, float $i, float $l, int $release): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_local_stiffness($e, $a, $i, $l, $release, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_released_local_stiffness_f32. */
    public static function releasedLocalStiffnessF32(float $e, float $a, float $i, float $l, int $release): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_local_stiffness_f32($e, $a, $i, $l, $release, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_released_fixed_end. */
    public static function releasedFixedEnd(float $l, array $fef, int $release): array
    {
        $ffi = Library::open();
        Library::needCount($fef, 6, 'fef');
        $cFef = Library::putFloats($ffi, $fef, 'double');
        $cOut = $ffi->new('double[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_fixed_end($l, $cFef, $release, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_released_fixed_end_f32. */
    public static function releasedFixedEndF32(float $l, array $fef, int $release): array
    {
        $ffi = Library::open();
        Library::needCount($fef, 6, 'fef');
        $cFef = Library::putFloats($ffi, $fef, 'float');
        $cOut = $ffi->new('float[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_fixed_end_f32($l, $cFef, $release, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_local_load. */
    public static function localLoad(float $qx, float $qy, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'double');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'double');
        $cOut = $ffi->new('double[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_local_load($qx, $qy, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_local_load_f32. */
    public static function localLoadF32(float $qx, float $qy, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'float');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'float');
        $cOut = $ffi->new('float[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_local_load_f32($qx, $qy, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_projected_load. */
    public static function projectedLoad(float $qy, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'double');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'double');
        $cOut = $ffi->new('double[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_projected_load($qy, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_projected_load_f32. */
    public static function projectedLoadF32(float $qy, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'float');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'float');
        $cOut = $ffi->new('float[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_projected_load_f32($qy, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_fef_uniform. */
    public static function fefUniform(float $w, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_uniform($w, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_uniform_f32. */
    public static function fefUniformF32(float $w, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_uniform_f32($w, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_partial_uniform. */
    public static function fefPartialUniform(float $w, float $a, float $b, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_partial_uniform($w, $a, $b, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_partial_uniform_f32. */
    public static function fefPartialUniformF32(float $w, float $a, float $b, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_partial_uniform_f32($w, $a, $b, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_point. */
    public static function fefPoint(float $p, float $a, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_point($p, $a, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_point_f32. */
    public static function fefPointF32(float $p, float $a, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_point_f32($p, $a, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_couple. */
    public static function fefCouple(float $m, float $a, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_couple($m, $a, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_couple_f32. */
    public static function fefCoupleF32(float $m, float $a, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_couple_f32($m, $a, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_linear. */
    public static function fefLinear(float $w1, float $w2, float $a, float $b, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_linear($w1, $w2, $a, $b, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_linear_f32. */
    public static function fefLinearF32(float $w1, float $w2, float $a, float $b, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_linear_f32($w1, $w2, $a, $b, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_axial_uniform. */
    public static function fefAxialUniform(float $n, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_uniform($n, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_axial_uniform_f32. */
    public static function fefAxialUniformF32(float $n, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_uniform_f32($n, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_axial_point. */
    public static function fefAxialPoint(float $p, float $a, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_point($p, $a, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_axial_point_f32. */
    public static function fefAxialPointF32(float $p, float $a, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_point_f32($p, $a, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_thermal. */
    public static function fefThermal(float $e, float $a, float $i, float $alpha, float $dt, float $dt_grad, float $depth): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_thermal($e, $a, $i, $alpha, $dt, $dt_grad, $depth, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_fef_thermal_f32. */
    public static function fefThermalF32(float $e, float $a, float $i, float $alpha, float $dt, float $dt_grad, float $depth): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_thermal_f32($e, $a, $i, $alpha, $dt, $dt_grad, $depth, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_section_forces. */
    public static function sectionForces(array $q, float $w, float $n, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($q, 6, 'q');
        $cQ = Library::putFloats($ffi, $q, 'double');
        $cOut = $ffi->new('double[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces($cQ, $w, $n, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 3);
    }
    /** Call rm_frame_section_forces_f32. */
    public static function sectionForcesF32(array $q, float $w, float $n, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($q, 6, 'q');
        $cQ = Library::putFloats($ffi, $q, 'float');
        $cOut = $ffi->new('float[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_f32($cQ, $w, $n, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 3);
    }
    /** Call rm_frame_section_deflection. */
    public static function sectionDeflection(array $d, float $e, float $i, float $w, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($d, 6, 'd');
        $cD = Library::putFloats($ffi, $d, 'double');
        $cOut = $ffi->new('double[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection($cD, $e, $i, $w, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_section_deflection_f32. */
    public static function sectionDeflectionF32(array $d, float $e, float $i, float $w, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($d, 6, 'd');
        $cD = Library::putFloats($ffi, $d, 'float');
        $cOut = $ffi->new('float[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_f32($cD, $e, $i, $w, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_section_forces_point. */
    public static function sectionForcesPoint(array $q, float $p, float $a, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($q, 6, 'q');
        $cQ = Library::putFloats($ffi, $q, 'double');
        $cOut = $ffi->new('double[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_point($cQ, $p, $a, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 3);
    }
    /** Call rm_frame_section_forces_point_f32. */
    public static function sectionForcesPointF32(array $q, float $p, float $a, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($q, 6, 'q');
        $cQ = Library::putFloats($ffi, $q, 'float');
        $cOut = $ffi->new('float[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_point_f32($cQ, $p, $a, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 3);
    }
    /** Call rm_frame_section_forces_linear. */
    public static function sectionForcesLinear(array $q, float $w1, float $w2, float $a, float $b, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($q, 6, 'q');
        $cQ = Library::putFloats($ffi, $q, 'double');
        $cOut = $ffi->new('double[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_linear($cQ, $w1, $w2, $a, $b, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 3);
    }
    /** Call rm_frame_section_forces_linear_f32. */
    public static function sectionForcesLinearF32(array $q, float $w1, float $w2, float $a, float $b, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($q, 6, 'q');
        $cQ = Library::putFloats($ffi, $q, 'float');
        $cOut = $ffi->new('float[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_linear_f32($cQ, $w1, $w2, $a, $b, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 3);
    }
    /** Call rm_frame_section_forces_couple. */
    public static function sectionForcesCouple(array $q, float $m, float $a, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($q, 6, 'q');
        $cQ = Library::putFloats($ffi, $q, 'double');
        $cOut = $ffi->new('double[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_couple($cQ, $m, $a, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 3);
    }
    /** Call rm_frame_section_forces_couple_f32. */
    public static function sectionForcesCoupleF32(array $q, float $m, float $a, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($q, 6, 'q');
        $cQ = Library::putFloats($ffi, $q, 'float');
        $cOut = $ffi->new('float[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_couple_f32($cQ, $m, $a, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 3);
    }
    /** Call rm_frame_section_deflection_point. */
    public static function sectionDeflectionPoint(array $d, float $e, float $i, float $p, float $a, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($d, 6, 'd');
        $cD = Library::putFloats($ffi, $d, 'double');
        $cOut = $ffi->new('double[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_point($cD, $e, $i, $p, $a, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_section_deflection_point_f32. */
    public static function sectionDeflectionPointF32(array $d, float $e, float $i, float $p, float $a, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($d, 6, 'd');
        $cD = Library::putFloats($ffi, $d, 'float');
        $cOut = $ffi->new('float[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_point_f32($cD, $e, $i, $p, $a, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_section_deflection_couple. */
    public static function sectionDeflectionCouple(array $d, float $e, float $i, float $m, float $a, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($d, 6, 'd');
        $cD = Library::putFloats($ffi, $d, 'double');
        $cOut = $ffi->new('double[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_couple($cD, $e, $i, $m, $a, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_section_deflection_couple_f32. */
    public static function sectionDeflectionCoupleF32(array $d, float $e, float $i, float $m, float $a, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($d, 6, 'd');
        $cD = Library::putFloats($ffi, $d, 'float');
        $cOut = $ffi->new('float[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_couple_f32($cD, $e, $i, $m, $a, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_section_deflection_linear. */
    public static function sectionDeflectionLinear(array $d, float $e, float $i, array $load, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($d, 6, 'd');
        $cD = Library::putFloats($ffi, $d, 'double');
        Library::needCount($load, 4, 'load');
        $cLoad = Library::putFloats($ffi, $load, 'double');
        $cOut = $ffi->new('double[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_linear($cD, $e, $i, $cLoad, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_section_deflection_linear_f32. */
    public static function sectionDeflectionLinearF32(array $d, float $e, float $i, array $load, float $l, float $x): array
    {
        $ffi = Library::open();
        Library::needCount($d, 6, 'd');
        $cD = Library::putFloats($ffi, $d, 'float');
        Library::needCount($load, 4, 'load');
        $cLoad = Library::putFloats($ffi, $load, 'float');
        $cOut = $ffi->new('float[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_linear_f32($cD, $e, $i, $cLoad, $l, $x, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 2);
    }
    /** Call rm_frame_ldlt_solve. */
    public static function ldltSolve(array &$a, int $a_len, array &$b, int $n): void
    {
        $ffi = Library::open();
        $cA = Library::putFloats($ffi, $a, 'double');
        $cB = Library::putFloats($ffi, $b, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_ldlt_solve($cA, $a_len, $cB, $n, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $a = Library::takeFloats($cA, count($a));
        $b = Library::takeFloats($cB, count($b));
    }
    /** Call rm_frame_ldlt_solve_f32. */
    public static function ldltSolveF32(array &$a, int $a_len, array &$b, int $n): void
    {
        $ffi = Library::open();
        $cA = Library::putFloats($ffi, $a, 'float');
        $cB = Library::putFloats($ffi, $b, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_ldlt_solve_f32($cA, $a_len, $cB, $n, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $a = Library::takeFloats($cA, count($a));
        $b = Library::takeFloats($cB, count($b));
    }
    /** Call rm_frame_frame3d_rotation. */
    public static function frame3dRotation(array $start, array $end, array $up): array
    {
        $ffi = Library::open();
        Library::needCount($start, 3, 'start');
        $cStart = Library::putFloats($ffi, $start, 'double');
        Library::needCount($end, 3, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'double');
        Library::needCount($up, 3, 'up');
        $cUp = Library::putFloats($ffi, $up, 'double');
        $cOut = $ffi->new('double[9]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_rotation($cStart, $cEnd, $cUp, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 9);
    }
    /** Call rm_frame_frame3d_local_stiffness. */
    public static function frame3dLocalStiffness(float $e, float $g, float $area, float $iy, float $iz, float $j, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_local_stiffness($e, $g, $area, $iy, $iz, $j, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 144);
    }
    /** Call rm_frame_frame3d_global_stiffness. */
    public static function frame3dGlobalStiffness(float $e, float $g, float $area, float $iy, float $iz, float $j, array $start, array $end, array $up): array
    {
        $ffi = Library::open();
        Library::needCount($start, 3, 'start');
        $cStart = Library::putFloats($ffi, $start, 'double');
        Library::needCount($end, 3, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'double');
        Library::needCount($up, 3, 'up');
        $cUp = Library::putFloats($ffi, $up, 'double');
        $cOut = $ffi->new('double[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_global_stiffness($e, $g, $area, $iy, $iz, $j, $cStart, $cEnd, $cUp, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 144);
    }
    /** Call rm_frame_frame3d_amplify_p_delta_af. */
    public static function frame3dAmplifyPDeltaAf(float $first_order, float $p, float $p_cr): float
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_amplify_p_delta_af($first_order, $p, $p_cr, \FFI::addr($cOut), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return (float) $cOut->cdata;
    }
    /** Call rm_frame_frame3d_combine. */
    public static function frame3dCombine(array $cases, array $factors, int $count, int $len, array &$out): void
    {
        $ffi = Library::open();
        $cCases = Library::putFloats($ffi, $cases, 'double');
        $cFactors = Library::putFloats($ffi, $factors, 'double');
        $cOut = Library::putFloats($ffi, $out, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_combine($cCases, $cFactors, $count, $len, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $out = Library::takeFloats($cOut, count($out));
    }
    /** Call rm_frame_frame3d_rotation_f32. */
    public static function frame3dRotationF32(array $start, array $end, array $up): array
    {
        $ffi = Library::open();
        Library::needCount($start, 3, 'start');
        $cStart = Library::putFloats($ffi, $start, 'float');
        Library::needCount($end, 3, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'float');
        Library::needCount($up, 3, 'up');
        $cUp = Library::putFloats($ffi, $up, 'float');
        $cOut = $ffi->new('float[9]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_rotation_f32($cStart, $cEnd, $cUp, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 9);
    }
    /** Call rm_frame_frame3d_local_stiffness_f32. */
    public static function frame3dLocalStiffnessF32(float $e, float $g, float $area, float $iy, float $iz, float $j, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_local_stiffness_f32($e, $g, $area, $iy, $iz, $j, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 144);
    }
    /** Call rm_frame_frame3d_global_stiffness_f32. */
    public static function frame3dGlobalStiffnessF32(float $e, float $g, float $area, float $iy, float $iz, float $j, array $start, array $end, array $up): array
    {
        $ffi = Library::open();
        Library::needCount($start, 3, 'start');
        $cStart = Library::putFloats($ffi, $start, 'float');
        Library::needCount($end, 3, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'float');
        Library::needCount($up, 3, 'up');
        $cUp = Library::putFloats($ffi, $up, 'float');
        $cOut = $ffi->new('float[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_global_stiffness_f32($e, $g, $area, $iy, $iz, $j, $cStart, $cEnd, $cUp, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 144);
    }
    /** Call rm_frame_frame3d_amplify_p_delta_af_f32. */
    public static function frame3dAmplifyPDeltaAfF32(float $first_order, float $p, float $p_cr): float
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_amplify_p_delta_af_f32($first_order, $p, $p_cr, \FFI::addr($cOut), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return (float) $cOut->cdata;
    }
    /** Call rm_frame_frame3d_combine_f32. */
    public static function frame3dCombineF32(array $cases, array $factors, int $count, int $len, array &$out): void
    {
        $ffi = Library::open();
        $cCases = Library::putFloats($ffi, $cases, 'float');
        $cFactors = Library::putFloats($ffi, $factors, 'float');
        $cOut = Library::putFloats($ffi, $out, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_combine_f32($cCases, $cFactors, $count, $len, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $out = Library::takeFloats($cOut, count($out));
    }
    /** Call rm_frame_inclined_rotation. */
    public static function inclinedRotation(float $cos, float $sin): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[9]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_inclined_rotation($cos, $sin, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 9);
    }
    /** Call rm_frame_inclined_restrain. */
    public static function inclinedRestrain(array &$k, int $k_len, array &$f, int $n, int $node, float $cos, float $sin): void
    {
        $ffi = Library::open();
        $cK = Library::putFloats($ffi, $k, 'double');
        $cF = Library::putFloats($ffi, $f, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_inclined_restrain($cK, $k_len, $cF, $n, $node, $cos, $sin, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $k = Library::takeFloats($cK, count($k));
        $f = Library::takeFloats($cF, count($f));
    }
    /** Call rm_frame_inclined_restore. */
    public static function inclinedRestore(array &$v, int $n, int $node, float $cos, float $sin): void
    {
        $ffi = Library::open();
        $cV = Library::putFloats($ffi, $v, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_inclined_restore($cV, $n, $node, $cos, $sin, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $v = Library::takeFloats($cV, count($v));
    }
    /** Call rm_frame_half_bandwidth. */
    public static function halfBandwidth(array $a, int $a_len, int $n): int
    {
        $ffi = Library::open();
        $cA = Library::putFloats($ffi, $a, 'double');
        $cOut = $ffi->new('size_t');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_half_bandwidth($cA, $a_len, $n, \FFI::addr($cOut), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return (int) $cOut->cdata;
    }
    /** Call rm_frame_band_from_dense. */
    public static function bandFromDense(array $a, int $a_len, int $n, int $bw, array &$band, int $band_len): void
    {
        $ffi = Library::open();
        $cA = Library::putFloats($ffi, $a, 'double');
        $cBand = Library::putFloats($ffi, $band, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_band_from_dense($cA, $a_len, $n, $bw, $cBand, $band_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $band = Library::takeFloats($cBand, count($band));
    }
    /** Call rm_frame_band_ldlt_solve. */
    public static function bandLdltSolve(array &$band, int $band_len, int $bw, array &$b, int $n): void
    {
        $ffi = Library::open();
        $cBand = Library::putFloats($ffi, $band, 'double');
        $cB = Library::putFloats($ffi, $b, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_band_ldlt_solve($cBand, $band_len, $bw, $cB, $n, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $band = Library::takeFloats($cBand, count($band));
        $b = Library::takeFloats($cB, count($b));
    }
    /** Call rm_frame_inclined_rotation_f32. */
    public static function inclinedRotationF32(float $cos, float $sin): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[9]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_inclined_rotation_f32($cos, $sin, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 9);
    }
    /** Call rm_frame_inclined_restrain_f32. */
    public static function inclinedRestrainF32(array &$k, int $k_len, array &$f, int $n, int $node, float $cos, float $sin): void
    {
        $ffi = Library::open();
        $cK = Library::putFloats($ffi, $k, 'float');
        $cF = Library::putFloats($ffi, $f, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_inclined_restrain_f32($cK, $k_len, $cF, $n, $node, $cos, $sin, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $k = Library::takeFloats($cK, count($k));
        $f = Library::takeFloats($cF, count($f));
    }
    /** Call rm_frame_inclined_restore_f32. */
    public static function inclinedRestoreF32(array &$v, int $n, int $node, float $cos, float $sin): void
    {
        $ffi = Library::open();
        $cV = Library::putFloats($ffi, $v, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_inclined_restore_f32($cV, $n, $node, $cos, $sin, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $v = Library::takeFloats($cV, count($v));
    }
    /** Call rm_frame_half_bandwidth_f32. */
    public static function halfBandwidthF32(array $a, int $a_len, int $n): int
    {
        $ffi = Library::open();
        $cA = Library::putFloats($ffi, $a, 'float');
        $cOut = $ffi->new('size_t');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_half_bandwidth_f32($cA, $a_len, $n, \FFI::addr($cOut), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return (int) $cOut->cdata;
    }
    /** Call rm_frame_band_from_dense_f32. */
    public static function bandFromDenseF32(array $a, int $a_len, int $n, int $bw, array &$band, int $band_len): void
    {
        $ffi = Library::open();
        $cA = Library::putFloats($ffi, $a, 'float');
        $cBand = Library::putFloats($ffi, $band, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_band_from_dense_f32($cA, $a_len, $n, $bw, $cBand, $band_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $band = Library::takeFloats($cBand, count($band));
    }
    /** Call rm_frame_band_ldlt_solve_f32. */
    public static function bandLdltSolveF32(array &$band, int $band_len, int $bw, array &$b, int $n): void
    {
        $ffi = Library::open();
        $cBand = Library::putFloats($ffi, $band, 'float');
        $cB = Library::putFloats($ffi, $b, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_band_ldlt_solve_f32($cBand, $band_len, $bw, $cB, $n, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $band = Library::takeFloats($cBand, count($band));
        $b = Library::takeFloats($cB, count($b));
    }
    /** Call rm_frame_work_len. */
    public static function workLen(int $n): int
    {
        $ffi = Library::open();
        $cOut = $ffi->new('size_t');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_work_len($n, \FFI::addr($cOut), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return (int) $cOut->cdata;
    }
    /** Call rm_frame_frame_local_geometric_stiffness. */
    public static function frameLocalGeometricStiffness(float $n, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_geometric_stiffness($n, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_frame_local_geometric_stiffness_f32. */
    public static function frameLocalGeometricStiffnessF32(float $n, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_geometric_stiffness_f32($n, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_frame_global_geometric_stiffness. */
    public static function frameGlobalGeometricStiffness(float $n, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'double');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'double');
        $cOut = $ffi->new('double[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_geometric_stiffness($n, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_frame_global_geometric_stiffness_f32. */
    public static function frameGlobalGeometricStiffnessF32(float $n, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'float');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'float');
        $cOut = $ffi->new('float[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_geometric_stiffness_f32($n, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_timoshenko_local_stiffness. */
    public static function timoshenkoLocalStiffness(float $e, float $g, float $a, float $a_shear, float $i, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_local_stiffness($e, $g, $a, $a_shear, $i, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_timoshenko_local_stiffness_f32. */
    public static function timoshenkoLocalStiffnessF32(float $e, float $g, float $a, float $a_shear, float $i, float $l): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_local_stiffness_f32($e, $g, $a, $a_shear, $i, $l, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_timoshenko_global_stiffness. */
    public static function timoshenkoGlobalStiffness(float $e, float $g, float $a, float $a_shear, float $i, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'double');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'double');
        $cOut = $ffi->new('double[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_global_stiffness($e, $g, $a, $a_shear, $i, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_timoshenko_global_stiffness_f32. */
    public static function timoshenkoGlobalStiffnessF32(float $e, float $g, float $a, float $a_shear, float $i, array $start, array $end): array
    {
        $ffi = Library::open();
        Library::needCount($start, 2, 'start');
        $cStart = Library::putFloats($ffi, $start, 'float');
        Library::needCount($end, 2, 'end');
        $cEnd = Library::putFloats($ffi, $end, 'float');
        $cOut = $ffi->new('float[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_global_stiffness_f32($e, $g, $a, $a_shear, $i, $cStart, $cEnd, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_spring_local_stiffness. */
    public static function springLocalStiffness(float $e, float $a, float $i, float $l, float $k1, float $k2): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('double[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_local_stiffness($e, $a, $i, $l, $k1, $k2, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_spring_local_stiffness_f32. */
    public static function springLocalStiffnessF32(float $e, float $a, float $i, float $l, float $k1, float $k2): array
    {
        $ffi = Library::open();
        $cOut = $ffi->new('float[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_local_stiffness_f32($e, $a, $i, $l, $k1, $k2, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 36);
    }
    /** Call rm_frame_spring_fixed_end. */
    public static function springFixedEnd(float $e, float $i, float $l, float $k1, float $k2, array $fef): array
    {
        $ffi = Library::open();
        Library::needCount($fef, 6, 'fef');
        $cFef = Library::putFloats($ffi, $fef, 'double');
        $cOut = $ffi->new('double[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_fixed_end($e, $i, $l, $k1, $k2, $cFef, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_spring_fixed_end_f32. */
    public static function springFixedEndF32(float $e, float $i, float $l, float $k1, float $k2, array $fef): array
    {
        $ffi = Library::open();
        Library::needCount($fef, 6, 'fef');
        $cFef = Library::putFloats($ffi, $fef, 'float');
        $cOut = $ffi->new('float[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_fixed_end_f32($e, $i, $l, $k1, $k2, $cFef, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeFloats($cOut, 6);
    }
    /** Call rm_frame_check_slices. */
    public static function checkSlices(int $n, int $work, int $disp, int $react): int
    {
        $ffi = Library::open();
        $cOut = $ffi->new('size_t');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_check_slices($n, $work, $disp, $react, \FFI::addr($cOut), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return (int) $cOut->cdata;
    }
    /** Call rm_frame_check_slices_f32. */
    public static function checkSlicesF32(int $n, int $work, int $disp, int $react): int
    {
        $ffi = Library::open();
        $cOut = $ffi->new('size_t');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_check_slices_f32($n, $work, $disp, $react, \FFI::addr($cOut), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return (int) $cOut->cdata;
    }
    /** Call rm_frame_truss_check. */
    public static function trussCheck(Truss $model): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_check(\FFI::addr($cModel), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
    }
    /** Call rm_frame_frame_check. */
    public static function frameCheck(FrameModel $model): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_check(\FFI::addr($cModel), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
    }
    /** Call rm_frame_truss_solve. */
    public static function trussSolve(Truss $model, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cWork = Library::putFloats($ffi, $work, 'double');
        $cDisp = Library::putFloats($ffi, $disp, 'double');
        $cReact = Library::putFloats($ffi, $react, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_solve(\FFI::addr($cModel), $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
    }
    /** Call rm_frame_bar_forces. */
    public static function barForces(Truss $model, array $disp, int $disp_len, array &$out, int $out_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cDisp = Library::putFloats($ffi, $disp, 'double');
        $cOut = Library::putFloats($ffi, $out, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_bar_forces(\FFI::addr($cModel), $cDisp, $disp_len, $cOut, $out_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $out = Library::takeFloats($cOut, count($out));
    }
    /** Call rm_frame_frame_solve. */
    public static function frameSolve(FrameModel $model, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cWork = Library::putFloats($ffi, $work, 'double');
        $cDisp = Library::putFloats($ffi, $disp, 'double');
        $cReact = Library::putFloats($ffi, $react, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_solve(\FFI::addr($cModel), $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
    }
    /** Call rm_frame_member_end_forces. */
    public static function memberEndForces(FrameModel $model, array $disp, int $disp_len, array &$out, int $out_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cDisp = Library::putFloats($ffi, $disp, 'double');
        $cOut = $ffi->new('double[' . $out_len . '][6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_member_end_forces(\FFI::addr($cModel), $cDisp, $disp_len, $cOut, $out_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $out = Library::takeRows($cOut, $out_len, 6);
    }
    /** Call rm_frame_frame_solve_with_axial. */
    public static function frameSolveWithAxial(FrameModel $model, array $axial, int $axial_len, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cAxial = Library::putFloats($ffi, $axial, 'double');
        $cWork = Library::putFloats($ffi, $work, 'double');
        $cDisp = Library::putFloats($ffi, $disp, 'double');
        $cReact = Library::putFloats($ffi, $react, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_solve_with_axial(\FFI::addr($cModel), $cAxial, $axial_len, $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
    }
    /** Call rm_frame_frame_solve_prescribed. */
    public static function frameSolvePrescribed(FrameModel $model, array $prescribed, int $prescribed_len, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cPrescribed = Library::putFloats($ffi, $prescribed, 'double');
        $cWork = Library::putFloats($ffi, $work, 'double');
        $cDisp = Library::putFloats($ffi, $disp, 'double');
        $cReact = Library::putFloats($ffi, $react, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_solve_prescribed(\FFI::addr($cModel), $cPrescribed, $prescribed_len, $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
    }
    /** Call rm_frame_truss_solve_imposed. */
    public static function trussSolveImposed(Truss $model, array $strain, int $strain_len, array $prescribed, int $prescribed_len, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cStrain = Library::putFloats($ffi, $strain, 'double');
        $cPrescribed = Library::putFloats($ffi, $prescribed, 'double');
        $cWork = Library::putFloats($ffi, $work, 'double');
        $cDisp = Library::putFloats($ffi, $disp, 'double');
        $cReact = Library::putFloats($ffi, $react, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_solve_imposed(\FFI::addr($cModel), $cStrain, $strain_len, $cPrescribed, $prescribed_len, $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
    }
    /** Call rm_frame_bar_forces_imposed. */
    public static function barForcesImposed(Truss $model, array $strain, int $strain_len, array $disp, int $disp_len, array &$out, int $out_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cStrain = Library::putFloats($ffi, $strain, 'double');
        $cDisp = Library::putFloats($ffi, $disp, 'double');
        $cOut = Library::putFloats($ffi, $out, 'double');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_bar_forces_imposed(\FFI::addr($cModel), $cStrain, $strain_len, $cDisp, $disp_len, $cOut, $out_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $out = Library::takeFloats($cOut, count($out));
    }
    /** Call rm_frame_truss_check_f32. */
    public static function trussCheckF32(TrussF32 $model): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_check_f32(\FFI::addr($cModel), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
    }
    /** Call rm_frame_frame_check_f32. */
    public static function frameCheckF32(FrameF32 $model): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_check_f32(\FFI::addr($cModel), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
    }
    /** Call rm_frame_truss_solve_f32. */
    public static function trussSolveF32(TrussF32 $model, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cWork = Library::putFloats($ffi, $work, 'float');
        $cDisp = Library::putFloats($ffi, $disp, 'float');
        $cReact = Library::putFloats($ffi, $react, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_solve_f32(\FFI::addr($cModel), $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
    }
    /** Call rm_frame_bar_forces_f32. */
    public static function barForcesF32(TrussF32 $model, array $disp, int $disp_len, array &$out, int $out_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cDisp = Library::putFloats($ffi, $disp, 'float');
        $cOut = Library::putFloats($ffi, $out, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_bar_forces_f32(\FFI::addr($cModel), $cDisp, $disp_len, $cOut, $out_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $out = Library::takeFloats($cOut, count($out));
    }
    /** Call rm_frame_frame_solve_f32. */
    public static function frameSolveF32(FrameF32 $model, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cWork = Library::putFloats($ffi, $work, 'float');
        $cDisp = Library::putFloats($ffi, $disp, 'float');
        $cReact = Library::putFloats($ffi, $react, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_solve_f32(\FFI::addr($cModel), $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
    }
    /** Call rm_frame_member_end_forces_f32. */
    public static function memberEndForcesF32(FrameF32 $model, array $disp, int $disp_len, array &$out, int $out_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cDisp = Library::putFloats($ffi, $disp, 'float');
        $cOut = $ffi->new('float[' . $out_len . '][6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_member_end_forces_f32(\FFI::addr($cModel), $cDisp, $disp_len, $cOut, $out_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $out = Library::takeRows($cOut, $out_len, 6);
    }
    /** Call rm_frame_frame_solve_with_axial_f32. */
    public static function frameSolveWithAxialF32(FrameF32 $model, array $axial, int $axial_len, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cAxial = Library::putFloats($ffi, $axial, 'float');
        $cWork = Library::putFloats($ffi, $work, 'float');
        $cDisp = Library::putFloats($ffi, $disp, 'float');
        $cReact = Library::putFloats($ffi, $react, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_solve_with_axial_f32(\FFI::addr($cModel), $cAxial, $axial_len, $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
    }
    /** Call rm_frame_frame_solve_prescribed_f32. */
    public static function frameSolvePrescribedF32(FrameF32 $model, array $prescribed, int $prescribed_len, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cPrescribed = Library::putFloats($ffi, $prescribed, 'float');
        $cWork = Library::putFloats($ffi, $work, 'float');
        $cDisp = Library::putFloats($ffi, $disp, 'float');
        $cReact = Library::putFloats($ffi, $react, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_solve_prescribed_f32(\FFI::addr($cModel), $cPrescribed, $prescribed_len, $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
    }
    /** Call rm_frame_truss_solve_imposed_f32. */
    public static function trussSolveImposedF32(TrussF32 $model, array $strain, int $strain_len, array $prescribed, int $prescribed_len, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cStrain = Library::putFloats($ffi, $strain, 'float');
        $cPrescribed = Library::putFloats($ffi, $prescribed, 'float');
        $cWork = Library::putFloats($ffi, $work, 'float');
        $cDisp = Library::putFloats($ffi, $disp, 'float');
        $cReact = Library::putFloats($ffi, $react, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_solve_imposed_f32(\FFI::addr($cModel), $cStrain, $strain_len, $cPrescribed, $prescribed_len, $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
    }
    /** Call rm_frame_bar_forces_imposed_f32. */
    public static function barForcesImposedF32(TrussF32 $model, array $strain, int $strain_len, array $disp, int $disp_len, array &$out, int $out_len): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cStrain = Library::putFloats($ffi, $strain, 'float');
        $cDisp = Library::putFloats($ffi, $disp, 'float');
        $cOut = Library::putFloats($ffi, $out, 'float');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_bar_forces_imposed_f32(\FFI::addr($cModel), $cStrain, $strain_len, $cDisp, $disp_len, $cOut, $out_len, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $out = Library::takeFloats($cOut, count($out));
    }
    /** Call rm_frame_frame_solve_p_delta. */
    public static function frameSolvePDelta(FrameModel $model, int $max_iter, float $tol, array &$axial, int $axial_len, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len, array &$iterations): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cAxial = Library::putFloats($ffi, $axial, 'double');
        $cWork = Library::putFloats($ffi, $work, 'double');
        $cDisp = Library::putFloats($ffi, $disp, 'double');
        $cReact = Library::putFloats($ffi, $react, 'double');
        $cIterations = $ffi->new('size_t');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_solve_p_delta(\FFI::addr($cModel), $max_iter, $tol, $cAxial, $axial_len, $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($cIterations), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $axial = Library::takeFloats($cAxial, count($axial));
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
        $iterations = [(int) $cIterations->cdata];
    }
    /** Call rm_frame_frame_solve_p_delta_f32. */
    public static function frameSolvePDeltaF32(FrameF32 $model, int $max_iter, float $tol, array &$axial, int $axial_len, array &$work, int $work_len, array &$disp, int $disp_len, array &$react, int $react_len, array &$iterations): void
    {
        $ffi = Library::open();
        $keep = [];
        $cModel = Library::packModel($ffi, $model, $keep);
        $cAxial = Library::putFloats($ffi, $axial, 'float');
        $cWork = Library::putFloats($ffi, $work, 'float');
        $cDisp = Library::putFloats($ffi, $disp, 'float');
        $cReact = Library::putFloats($ffi, $react, 'float');
        $cIterations = $ffi->new('size_t');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_solve_p_delta_f32(\FFI::addr($cModel), $max_iter, $tol, $cAxial, $axial_len, $cWork, $work_len, $cDisp, $disp_len, $cReact, $react_len, \FFI::addr($cIterations), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        $axial = Library::takeFloats($cAxial, count($axial));
        $work = Library::takeFloats($cWork, count($work));
        $disp = Library::takeFloats($cDisp, count($disp));
        $react = Library::takeFloats($cReact, count($react));
        $iterations = [(int) $cIterations->cdata];
    }
    /** Call rm_frame_note_text. */
    public static function noteText(int $note): string
    {
        return Library::open()->rm_frame_note_text($note);
    }
    /** Call rm_frame_frame_local_stiffness_u. */
    public static function frameLocalStiffnessU(Measured $e, Measured $a, Measured $i, Measured $l): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_stiffness_u($cE, $cA, $cI, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_frame_local_stiffness_propagate. */
    public static function frameLocalStiffnessPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 4, 'value');
        Library::needCount($stdDev, 4, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[36]');
        $outDev = $ffi->new('double[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('double[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_stiffness_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 144),
        );
    }
    /** Call rm_frame_frame_local_stiffness_f32_u. */
    public static function frameLocalStiffnessF32U(Measured $e, Measured $a, Measured $i, Measured $l): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_stiffness_f32_u($cE, $cA, $cI, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_frame_local_stiffness_f32_propagate. */
    public static function frameLocalStiffnessF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 4, 'value');
        Library::needCount($stdDev, 4, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[36]');
        $outDev = $ffi->new('float[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('float[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_stiffness_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 144),
        );
    }
    /** Call rm_frame_frame_local_geometric_stiffness_u. */
    public static function frameLocalGeometricStiffnessU(Measured $n, Measured $l): array
    {
        $ffi = Library::open();
        $cN = Library::putMeasured($ffi, $n, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_geometric_stiffness_u($cN, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_frame_local_geometric_stiffness_propagate. */
    public static function frameLocalGeometricStiffnessPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 2, 'value');
        Library::needCount($stdDev, 2, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[36]');
        $outDev = $ffi->new('double[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('double[72]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_geometric_stiffness_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 72),
        );
    }
    /** Call rm_frame_frame_local_geometric_stiffness_f32_u. */
    public static function frameLocalGeometricStiffnessF32U(Measured $n, Measured $l): array
    {
        $ffi = Library::open();
        $cN = Library::putMeasured($ffi, $n, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_geometric_stiffness_f32_u($cN, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_frame_local_geometric_stiffness_f32_propagate. */
    public static function frameLocalGeometricStiffnessF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 2, 'value');
        Library::needCount($stdDev, 2, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[36]');
        $outDev = $ffi->new('float[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('float[72]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_local_geometric_stiffness_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 72),
        );
    }
    /** Call rm_frame_released_local_stiffness_u. */
    public static function releasedLocalStiffnessU(Measured $e, Measured $a, Measured $i, Measured $l, int $release): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_local_stiffness_u($cE, $cA, $cI, $cL, $release, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_released_local_stiffness_propagate. */
    public static function releasedLocalStiffnessPropagate(array $value, array $stdDev, ?array $corr, int $release): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 4, 'value');
        Library::needCount($stdDev, 4, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[36]');
        $outDev = $ffi->new('double[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('double[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_local_stiffness_propagate($cValue, $cDev, $cCorr, $release, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 144),
        );
    }
    /** Call rm_frame_released_local_stiffness_f32_u. */
    public static function releasedLocalStiffnessF32U(Measured $e, Measured $a, Measured $i, Measured $l, int $release): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_local_stiffness_f32_u($cE, $cA, $cI, $cL, $release, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_released_local_stiffness_f32_propagate. */
    public static function releasedLocalStiffnessF32Propagate(array $value, array $stdDev, ?array $corr, int $release): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 4, 'value');
        Library::needCount($stdDev, 4, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[36]');
        $outDev = $ffi->new('float[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('float[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_local_stiffness_f32_propagate($cValue, $cDev, $cCorr, $release, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 144),
        );
    }
    /** Call rm_frame_timoshenko_local_stiffness_u. */
    public static function timoshenkoLocalStiffnessU(Measured $e, Measured $g, Measured $a, Measured $a_shear, Measured $i, Measured $l): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cG = Library::putMeasured($ffi, $g, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cA_shear = Library::putMeasured($ffi, $a_shear, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_local_stiffness_u($cE, $cG, $cA, $cA_shear, $cI, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_timoshenko_local_stiffness_propagate. */
    public static function timoshenkoLocalStiffnessPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 6, 'value');
        Library::needCount($stdDev, 6, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[36]');
        $outDev = $ffi->new('double[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('double[216]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_local_stiffness_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 216),
        );
    }
    /** Call rm_frame_timoshenko_local_stiffness_f32_u. */
    public static function timoshenkoLocalStiffnessF32U(Measured $e, Measured $g, Measured $a, Measured $a_shear, Measured $i, Measured $l): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cG = Library::putMeasured($ffi, $g, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cA_shear = Library::putMeasured($ffi, $a_shear, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_local_stiffness_f32_u($cE, $cG, $cA, $cA_shear, $cI, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_timoshenko_local_stiffness_f32_propagate. */
    public static function timoshenkoLocalStiffnessF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 6, 'value');
        Library::needCount($stdDev, 6, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[36]');
        $outDev = $ffi->new('float[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('float[216]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_local_stiffness_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 216),
        );
    }
    /** Call rm_frame_spring_local_stiffness_u. */
    public static function springLocalStiffnessU(Measured $e, Measured $a, Measured $i, Measured $l, Measured $k1, Measured $k2): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cK1 = Library::putMeasured($ffi, $k1, 'rm_measured');
        $cK2 = Library::putMeasured($ffi, $k2, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_local_stiffness_u($cE, $cA, $cI, $cL, $cK1, $cK2, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_spring_local_stiffness_propagate. */
    public static function springLocalStiffnessPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 6, 'value');
        Library::needCount($stdDev, 6, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[36]');
        $outDev = $ffi->new('double[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('double[216]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_local_stiffness_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 216),
        );
    }
    /** Call rm_frame_spring_local_stiffness_f32_u. */
    public static function springLocalStiffnessF32U(Measured $e, Measured $a, Measured $i, Measured $l, Measured $k1, Measured $k2): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cK1 = Library::putMeasured($ffi, $k1, 'rm_measured_f32');
        $cK2 = Library::putMeasured($ffi, $k2, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_local_stiffness_f32_u($cE, $cA, $cI, $cL, $cK1, $cK2, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_spring_local_stiffness_f32_propagate. */
    public static function springLocalStiffnessF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 6, 'value');
        Library::needCount($stdDev, 6, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[36]');
        $outDev = $ffi->new('float[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('float[216]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_local_stiffness_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 216),
        );
    }
    /** Call rm_frame_inclined_rotation_u. */
    public static function inclinedRotationU(Measured $cos, Measured $sin): array
    {
        $ffi = Library::open();
        $cCos = Library::putMeasured($ffi, $cos, 'rm_measured');
        $cSin = Library::putMeasured($ffi, $sin, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[9]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_inclined_rotation_u($cCos, $cSin, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 9);
    }
    /** Call rm_frame_inclined_rotation_propagate. */
    public static function inclinedRotationPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 2, 'value');
        Library::needCount($stdDev, 2, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[9]');
        $outDev = $ffi->new('double[9]');
        $outNote = $ffi->new('int32_t[9]');
        $outGrad = $ffi->new('double[18]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_inclined_rotation_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 9),
            Library::takeFloats($outDev, 9),
            Library::takeInts($outNote, 9),
            Library::takeFloats($outGrad, 18),
        );
    }
    /** Call rm_frame_inclined_rotation_f32_u. */
    public static function inclinedRotationF32U(Measured $cos, Measured $sin): array
    {
        $ffi = Library::open();
        $cCos = Library::putMeasured($ffi, $cos, 'rm_measured_f32');
        $cSin = Library::putMeasured($ffi, $sin, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[9]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_inclined_rotation_f32_u($cCos, $cSin, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 9);
    }
    /** Call rm_frame_inclined_rotation_f32_propagate. */
    public static function inclinedRotationF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 2, 'value');
        Library::needCount($stdDev, 2, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[9]');
        $outDev = $ffi->new('float[9]');
        $outNote = $ffi->new('int32_t[9]');
        $outGrad = $ffi->new('float[18]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_inclined_rotation_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 9),
            Library::takeFloats($outDev, 9),
            Library::takeInts($outNote, 9),
            Library::takeFloats($outGrad, 18),
        );
    }
    /** Call rm_frame_fef_uniform_u. */
    public static function fefUniformU(Measured $w, Measured $l): array
    {
        $ffi = Library::open();
        $cW = Library::putMeasured($ffi, $w, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_uniform_u($cW, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_uniform_propagate. */
    public static function fefUniformPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 2, 'value');
        Library::needCount($stdDev, 2, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[6]');
        $outDev = $ffi->new('double[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('double[12]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_uniform_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 12),
        );
    }
    /** Call rm_frame_fef_uniform_f32_u. */
    public static function fefUniformF32U(Measured $w, Measured $l): array
    {
        $ffi = Library::open();
        $cW = Library::putMeasured($ffi, $w, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_uniform_f32_u($cW, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_uniform_f32_propagate. */
    public static function fefUniformF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 2, 'value');
        Library::needCount($stdDev, 2, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[6]');
        $outDev = $ffi->new('float[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('float[12]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_uniform_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 12),
        );
    }
    /** Call rm_frame_fef_partial_uniform_u. */
    public static function fefPartialUniformU(Measured $w, Measured $a, Measured $b, Measured $l): array
    {
        $ffi = Library::open();
        $cW = Library::putMeasured($ffi, $w, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cB = Library::putMeasured($ffi, $b, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_partial_uniform_u($cW, $cA, $cB, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_partial_uniform_propagate. */
    public static function fefPartialUniformPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 4, 'value');
        Library::needCount($stdDev, 4, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[6]');
        $outDev = $ffi->new('double[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('double[24]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_partial_uniform_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 24),
        );
    }
    /** Call rm_frame_fef_partial_uniform_f32_u. */
    public static function fefPartialUniformF32U(Measured $w, Measured $a, Measured $b, Measured $l): array
    {
        $ffi = Library::open();
        $cW = Library::putMeasured($ffi, $w, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cB = Library::putMeasured($ffi, $b, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_partial_uniform_f32_u($cW, $cA, $cB, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_partial_uniform_f32_propagate. */
    public static function fefPartialUniformF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 4, 'value');
        Library::needCount($stdDev, 4, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[6]');
        $outDev = $ffi->new('float[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('float[24]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_partial_uniform_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 24),
        );
    }
    /** Call rm_frame_fef_point_u. */
    public static function fefPointU(Measured $p, Measured $a, Measured $l): array
    {
        $ffi = Library::open();
        $cP = Library::putMeasured($ffi, $p, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_point_u($cP, $cA, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_point_propagate. */
    public static function fefPointPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 3, 'value');
        Library::needCount($stdDev, 3, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[6]');
        $outDev = $ffi->new('double[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('double[18]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_point_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 18),
        );
    }
    /** Call rm_frame_fef_point_f32_u. */
    public static function fefPointF32U(Measured $p, Measured $a, Measured $l): array
    {
        $ffi = Library::open();
        $cP = Library::putMeasured($ffi, $p, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_point_f32_u($cP, $cA, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_point_f32_propagate. */
    public static function fefPointF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 3, 'value');
        Library::needCount($stdDev, 3, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[6]');
        $outDev = $ffi->new('float[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('float[18]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_point_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 18),
        );
    }
    /** Call rm_frame_fef_couple_u. */
    public static function fefCoupleU(Measured $m, Measured $a, Measured $l): array
    {
        $ffi = Library::open();
        $cM = Library::putMeasured($ffi, $m, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_couple_u($cM, $cA, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_couple_propagate. */
    public static function fefCouplePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 3, 'value');
        Library::needCount($stdDev, 3, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[6]');
        $outDev = $ffi->new('double[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('double[18]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_couple_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 18),
        );
    }
    /** Call rm_frame_fef_couple_f32_u. */
    public static function fefCoupleF32U(Measured $m, Measured $a, Measured $l): array
    {
        $ffi = Library::open();
        $cM = Library::putMeasured($ffi, $m, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_couple_f32_u($cM, $cA, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_couple_f32_propagate. */
    public static function fefCoupleF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 3, 'value');
        Library::needCount($stdDev, 3, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[6]');
        $outDev = $ffi->new('float[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('float[18]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_couple_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 18),
        );
    }
    /** Call rm_frame_fef_linear_u. */
    public static function fefLinearU(Measured $w1, Measured $w2, Measured $a, Measured $b, Measured $l): array
    {
        $ffi = Library::open();
        $cW1 = Library::putMeasured($ffi, $w1, 'rm_measured');
        $cW2 = Library::putMeasured($ffi, $w2, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cB = Library::putMeasured($ffi, $b, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_linear_u($cW1, $cW2, $cA, $cB, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_linear_propagate. */
    public static function fefLinearPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 5, 'value');
        Library::needCount($stdDev, 5, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[6]');
        $outDev = $ffi->new('double[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('double[30]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_linear_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 30),
        );
    }
    /** Call rm_frame_fef_linear_f32_u. */
    public static function fefLinearF32U(Measured $w1, Measured $w2, Measured $a, Measured $b, Measured $l): array
    {
        $ffi = Library::open();
        $cW1 = Library::putMeasured($ffi, $w1, 'rm_measured_f32');
        $cW2 = Library::putMeasured($ffi, $w2, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cB = Library::putMeasured($ffi, $b, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_linear_f32_u($cW1, $cW2, $cA, $cB, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_linear_f32_propagate. */
    public static function fefLinearF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 5, 'value');
        Library::needCount($stdDev, 5, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[6]');
        $outDev = $ffi->new('float[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('float[30]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_linear_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 30),
        );
    }
    /** Call rm_frame_fef_axial_uniform_u. */
    public static function fefAxialUniformU(Measured $n, Measured $l): array
    {
        $ffi = Library::open();
        $cN = Library::putMeasured($ffi, $n, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_uniform_u($cN, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_axial_uniform_propagate. */
    public static function fefAxialUniformPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 2, 'value');
        Library::needCount($stdDev, 2, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[6]');
        $outDev = $ffi->new('double[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('double[12]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_uniform_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 12),
        );
    }
    /** Call rm_frame_fef_axial_uniform_f32_u. */
    public static function fefAxialUniformF32U(Measured $n, Measured $l): array
    {
        $ffi = Library::open();
        $cN = Library::putMeasured($ffi, $n, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_uniform_f32_u($cN, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_axial_uniform_f32_propagate. */
    public static function fefAxialUniformF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 2, 'value');
        Library::needCount($stdDev, 2, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[6]');
        $outDev = $ffi->new('float[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('float[12]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_uniform_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 12),
        );
    }
    /** Call rm_frame_fef_axial_point_u. */
    public static function fefAxialPointU(Measured $p, Measured $a, Measured $l): array
    {
        $ffi = Library::open();
        $cP = Library::putMeasured($ffi, $p, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_point_u($cP, $cA, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_axial_point_propagate. */
    public static function fefAxialPointPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 3, 'value');
        Library::needCount($stdDev, 3, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[6]');
        $outDev = $ffi->new('double[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('double[18]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_point_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 18),
        );
    }
    /** Call rm_frame_fef_axial_point_f32_u. */
    public static function fefAxialPointF32U(Measured $p, Measured $a, Measured $l): array
    {
        $ffi = Library::open();
        $cP = Library::putMeasured($ffi, $p, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_point_f32_u($cP, $cA, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_axial_point_f32_propagate. */
    public static function fefAxialPointF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 3, 'value');
        Library::needCount($stdDev, 3, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[6]');
        $outDev = $ffi->new('float[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('float[18]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_axial_point_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 18),
        );
    }
    /** Call rm_frame_fef_thermal_u. */
    public static function fefThermalU(Measured $e, Measured $a, Measured $i, Measured $alpha, Measured $dt, Measured $dt_grad, Measured $depth): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cAlpha = Library::putMeasured($ffi, $alpha, 'rm_measured');
        $cDt = Library::putMeasured($ffi, $dt, 'rm_measured');
        $cDt_grad = Library::putMeasured($ffi, $dt_grad, 'rm_measured');
        $cDepth = Library::putMeasured($ffi, $depth, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_thermal_u($cE, $cA, $cI, $cAlpha, $cDt, $cDt_grad, $cDepth, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_thermal_propagate. */
    public static function fefThermalPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 7, 'value');
        Library::needCount($stdDev, 7, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[6]');
        $outDev = $ffi->new('double[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('double[42]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_thermal_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 42),
        );
    }
    /** Call rm_frame_fef_thermal_f32_u. */
    public static function fefThermalF32U(Measured $e, Measured $a, Measured $i, Measured $alpha, Measured $dt, Measured $dt_grad, Measured $depth): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cAlpha = Library::putMeasured($ffi, $alpha, 'rm_measured_f32');
        $cDt = Library::putMeasured($ffi, $dt, 'rm_measured_f32');
        $cDt_grad = Library::putMeasured($ffi, $dt_grad, 'rm_measured_f32');
        $cDepth = Library::putMeasured($ffi, $depth, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_thermal_f32_u($cE, $cA, $cI, $cAlpha, $cDt, $cDt_grad, $cDepth, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_fef_thermal_f32_propagate. */
    public static function fefThermalF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 7, 'value');
        Library::needCount($stdDev, 7, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[6]');
        $outDev = $ffi->new('float[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('float[42]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_fef_thermal_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 42),
        );
    }
    /** Call rm_frame_frame3d_local_stiffness_u. */
    public static function frame3dLocalStiffnessU(Measured $e, Measured $g, Measured $area, Measured $iy, Measured $iz, Measured $j, Measured $l): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cG = Library::putMeasured($ffi, $g, 'rm_measured');
        $cArea = Library::putMeasured($ffi, $area, 'rm_measured');
        $cIy = Library::putMeasured($ffi, $iy, 'rm_measured');
        $cIz = Library::putMeasured($ffi, $iz, 'rm_measured');
        $cJ = Library::putMeasured($ffi, $j, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_local_stiffness_u($cE, $cG, $cArea, $cIy, $cIz, $cJ, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 144);
    }
    /** Call rm_frame_frame3d_local_stiffness_propagate. */
    public static function frame3dLocalStiffnessPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 7, 'value');
        Library::needCount($stdDev, 7, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[144]');
        $outDev = $ffi->new('double[144]');
        $outNote = $ffi->new('int32_t[144]');
        $outGrad = $ffi->new('double[1008]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_local_stiffness_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 144),
            Library::takeFloats($outDev, 144),
            Library::takeInts($outNote, 144),
            Library::takeFloats($outGrad, 1008),
        );
    }
    /** Call rm_frame_frame3d_local_stiffness_f32_u. */
    public static function frame3dLocalStiffnessF32U(Measured $e, Measured $g, Measured $area, Measured $iy, Measured $iz, Measured $j, Measured $l): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cG = Library::putMeasured($ffi, $g, 'rm_measured_f32');
        $cArea = Library::putMeasured($ffi, $area, 'rm_measured_f32');
        $cIy = Library::putMeasured($ffi, $iy, 'rm_measured_f32');
        $cIz = Library::putMeasured($ffi, $iz, 'rm_measured_f32');
        $cJ = Library::putMeasured($ffi, $j, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_local_stiffness_f32_u($cE, $cG, $cArea, $cIy, $cIz, $cJ, $cL, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 144);
    }
    /** Call rm_frame_frame3d_local_stiffness_f32_propagate. */
    public static function frame3dLocalStiffnessF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 7, 'value');
        Library::needCount($stdDev, 7, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[144]');
        $outDev = $ffi->new('float[144]');
        $outNote = $ffi->new('int32_t[144]');
        $outGrad = $ffi->new('float[1008]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_local_stiffness_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 144),
            Library::takeFloats($outDev, 144),
            Library::takeInts($outNote, 144),
            Library::takeFloats($outGrad, 1008),
        );
    }
    /** Call rm_frame_frame3d_amplify_p_delta_af_u. */
    public static function frame3dAmplifyPDeltaAfU(Measured $first_order, Measured $p, Measured $p_cr): MeasuredOut
    {
        $ffi = Library::open();
        $cFirst_order = Library::putMeasured($ffi, $first_order, 'rm_measured');
        $cP = Library::putMeasured($ffi, $p, 'rm_measured');
        $cP_cr = Library::putMeasured($ffi, $p_cr, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_amplify_p_delta_af_u($cFirst_order, $cP, $cP_cr, \FFI::addr($cOut), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new MeasuredOut((float) $cOut->value, (float) $cOut->std_dev, (int) $cOut->note);
    }
    /** Call rm_frame_frame3d_amplify_p_delta_af_propagate. */
    public static function frame3dAmplifyPDeltaAfPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 3, 'value');
        Library::needCount($stdDev, 3, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[1]');
        $outDev = $ffi->new('double[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('double[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_amplify_p_delta_af_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 1),
            Library::takeFloats($outDev, 1),
            Library::takeInts($outNote, 1),
            Library::takeFloats($outGrad, 3),
        );
    }
    /** Call rm_frame_frame3d_amplify_p_delta_af_f32_u. */
    public static function frame3dAmplifyPDeltaAfF32U(Measured $first_order, Measured $p, Measured $p_cr): MeasuredOut
    {
        $ffi = Library::open();
        $cFirst_order = Library::putMeasured($ffi, $first_order, 'rm_measured_f32');
        $cP = Library::putMeasured($ffi, $p, 'rm_measured_f32');
        $cP_cr = Library::putMeasured($ffi, $p_cr, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_amplify_p_delta_af_f32_u($cFirst_order, $cP, $cP_cr, \FFI::addr($cOut), \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new MeasuredOut((float) $cOut->value, (float) $cOut->std_dev, (int) $cOut->note);
    }
    /** Call rm_frame_frame3d_amplify_p_delta_af_f32_propagate. */
    public static function frame3dAmplifyPDeltaAfF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 3, 'value');
        Library::needCount($stdDev, 3, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[1]');
        $outDev = $ffi->new('float[1]');
        $outNote = $ffi->new('int32_t[1]');
        $outGrad = $ffi->new('float[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_amplify_p_delta_af_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 1),
            Library::takeFloats($outDev, 1),
            Library::takeInts($outNote, 1),
            Library::takeFloats($outGrad, 3),
        );
    }
    /** Call rm_frame_frame_global_stiffness_u. */
    public static function frameGlobalStiffnessU(Measured $e, Measured $a, Measured $i, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_stiffness_u($cE, $cA, $cI, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_frame_global_stiffness_propagate. */
    public static function frameGlobalStiffnessPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 7, 'value');
        Library::needCount($stdDev, 7, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[36]');
        $outDev = $ffi->new('double[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('double[252]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_stiffness_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 252),
        );
    }
    /** Call rm_frame_frame_global_stiffness_f32_u. */
    public static function frameGlobalStiffnessF32U(Measured $e, Measured $a, Measured $i, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured_f32');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured_f32');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured_f32');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_stiffness_f32_u($cE, $cA, $cI, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_frame_global_stiffness_f32_propagate. */
    public static function frameGlobalStiffnessF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 7, 'value');
        Library::needCount($stdDev, 7, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[36]');
        $outDev = $ffi->new('float[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('float[252]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_stiffness_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 252),
        );
    }
    /** Call rm_frame_truss_global_stiffness_u. */
    public static function trussGlobalStiffnessU(Measured $e, Measured $a, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[16]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_global_stiffness_u($cE, $cA, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 16);
    }
    /** Call rm_frame_truss_global_stiffness_propagate. */
    public static function trussGlobalStiffnessPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 6, 'value');
        Library::needCount($stdDev, 6, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[16]');
        $outDev = $ffi->new('double[16]');
        $outNote = $ffi->new('int32_t[16]');
        $outGrad = $ffi->new('double[96]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_global_stiffness_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 16),
            Library::takeFloats($outDev, 16),
            Library::takeInts($outNote, 16),
            Library::takeFloats($outGrad, 96),
        );
    }
    /** Call rm_frame_truss_global_stiffness_f32_u. */
    public static function trussGlobalStiffnessF32U(Measured $e, Measured $a, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured_f32');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured_f32');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured_f32');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[16]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_global_stiffness_f32_u($cE, $cA, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 16);
    }
    /** Call rm_frame_truss_global_stiffness_f32_propagate. */
    public static function trussGlobalStiffnessF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 6, 'value');
        Library::needCount($stdDev, 6, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[16]');
        $outDev = $ffi->new('float[16]');
        $outNote = $ffi->new('int32_t[16]');
        $outGrad = $ffi->new('float[96]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_truss_global_stiffness_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 16),
            Library::takeFloats($outDev, 16),
            Library::takeInts($outNote, 16),
            Library::takeFloats($outGrad, 96),
        );
    }
    /** Call rm_frame_frame_global_geometric_stiffness_u. */
    public static function frameGlobalGeometricStiffnessU(Measured $n, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cN = Library::putMeasured($ffi, $n, 'rm_measured');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_geometric_stiffness_u($cN, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_frame_global_geometric_stiffness_propagate. */
    public static function frameGlobalGeometricStiffnessPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 5, 'value');
        Library::needCount($stdDev, 5, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[36]');
        $outDev = $ffi->new('double[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('double[180]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_geometric_stiffness_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 180),
        );
    }
    /** Call rm_frame_frame_global_geometric_stiffness_f32_u. */
    public static function frameGlobalGeometricStiffnessF32U(Measured $n, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cN = Library::putMeasured($ffi, $n, 'rm_measured_f32');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured_f32');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured_f32');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured_f32');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_geometric_stiffness_f32_u($cN, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_frame_global_geometric_stiffness_f32_propagate. */
    public static function frameGlobalGeometricStiffnessF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 5, 'value');
        Library::needCount($stdDev, 5, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[36]');
        $outDev = $ffi->new('float[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('float[180]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame_global_geometric_stiffness_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 180),
        );
    }
    /** Call rm_frame_frame3d_global_stiffness_u. */
    public static function frame3dGlobalStiffnessU(Measured $e, Measured $g, Measured $area, Measured $iy, Measured $iz, Measured $j, Measured $s0, Measured $s1, Measured $s2, Measured $t0, Measured $t1, Measured $t2, Measured $u0, Measured $u1, Measured $u2): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cG = Library::putMeasured($ffi, $g, 'rm_measured');
        $cArea = Library::putMeasured($ffi, $area, 'rm_measured');
        $cIy = Library::putMeasured($ffi, $iy, 'rm_measured');
        $cIz = Library::putMeasured($ffi, $iz, 'rm_measured');
        $cJ = Library::putMeasured($ffi, $j, 'rm_measured');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured');
        $cS2 = Library::putMeasured($ffi, $s2, 'rm_measured');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured');
        $cT2 = Library::putMeasured($ffi, $t2, 'rm_measured');
        $cU0 = Library::putMeasured($ffi, $u0, 'rm_measured');
        $cU1 = Library::putMeasured($ffi, $u1, 'rm_measured');
        $cU2 = Library::putMeasured($ffi, $u2, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_global_stiffness_u($cE, $cG, $cArea, $cIy, $cIz, $cJ, $cS0, $cS1, $cS2, $cT0, $cT1, $cT2, $cU0, $cU1, $cU2, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 144);
    }
    /** Call rm_frame_frame3d_global_stiffness_propagate. */
    public static function frame3dGlobalStiffnessPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 15, 'value');
        Library::needCount($stdDev, 15, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[144]');
        $outDev = $ffi->new('double[144]');
        $outNote = $ffi->new('int32_t[144]');
        $outGrad = $ffi->new('double[2160]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_global_stiffness_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 144),
            Library::takeFloats($outDev, 144),
            Library::takeInts($outNote, 144),
            Library::takeFloats($outGrad, 2160),
        );
    }
    /** Call rm_frame_frame3d_global_stiffness_f32_u. */
    public static function frame3dGlobalStiffnessF32U(Measured $e, Measured $g, Measured $area, Measured $iy, Measured $iz, Measured $j, Measured $s0, Measured $s1, Measured $s2, Measured $t0, Measured $t1, Measured $t2, Measured $u0, Measured $u1, Measured $u2): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cG = Library::putMeasured($ffi, $g, 'rm_measured_f32');
        $cArea = Library::putMeasured($ffi, $area, 'rm_measured_f32');
        $cIy = Library::putMeasured($ffi, $iy, 'rm_measured_f32');
        $cIz = Library::putMeasured($ffi, $iz, 'rm_measured_f32');
        $cJ = Library::putMeasured($ffi, $j, 'rm_measured_f32');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured_f32');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured_f32');
        $cS2 = Library::putMeasured($ffi, $s2, 'rm_measured_f32');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured_f32');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured_f32');
        $cT2 = Library::putMeasured($ffi, $t2, 'rm_measured_f32');
        $cU0 = Library::putMeasured($ffi, $u0, 'rm_measured_f32');
        $cU1 = Library::putMeasured($ffi, $u1, 'rm_measured_f32');
        $cU2 = Library::putMeasured($ffi, $u2, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[144]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_global_stiffness_f32_u($cE, $cG, $cArea, $cIy, $cIz, $cJ, $cS0, $cS1, $cS2, $cT0, $cT1, $cT2, $cU0, $cU1, $cU2, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 144);
    }
    /** Call rm_frame_frame3d_global_stiffness_f32_propagate. */
    public static function frame3dGlobalStiffnessF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 15, 'value');
        Library::needCount($stdDev, 15, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[144]');
        $outDev = $ffi->new('float[144]');
        $outNote = $ffi->new('int32_t[144]');
        $outGrad = $ffi->new('float[2160]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_frame3d_global_stiffness_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 144),
            Library::takeFloats($outDev, 144),
            Library::takeInts($outNote, 144),
            Library::takeFloats($outGrad, 2160),
        );
    }
    /** Call rm_frame_local_load_u. */
    public static function localLoadU(Measured $qx, Measured $qy, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cQx = Library::putMeasured($ffi, $qx, 'rm_measured');
        $cQy = Library::putMeasured($ffi, $qy, 'rm_measured');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_local_load_u($cQx, $cQy, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_local_load_propagate. */
    public static function localLoadPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 6, 'value');
        Library::needCount($stdDev, 6, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[2]');
        $outDev = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[12]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_local_load_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 12),
        );
    }
    /** Call rm_frame_local_load_f32_u. */
    public static function localLoadF32U(Measured $qx, Measured $qy, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cQx = Library::putMeasured($ffi, $qx, 'rm_measured_f32');
        $cQy = Library::putMeasured($ffi, $qy, 'rm_measured_f32');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured_f32');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured_f32');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured_f32');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_local_load_f32_u($cQx, $cQy, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_local_load_f32_propagate. */
    public static function localLoadF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 6, 'value');
        Library::needCount($stdDev, 6, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[2]');
        $outDev = $ffi->new('float[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('float[12]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_local_load_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 12),
        );
    }
    /** Call rm_frame_projected_load_u. */
    public static function projectedLoadU(Measured $qy, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cQy = Library::putMeasured($ffi, $qy, 'rm_measured');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_projected_load_u($cQy, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_projected_load_propagate. */
    public static function projectedLoadPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 5, 'value');
        Library::needCount($stdDev, 5, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[2]');
        $outDev = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[10]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_projected_load_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 10),
        );
    }
    /** Call rm_frame_projected_load_f32_u. */
    public static function projectedLoadF32U(Measured $qy, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cQy = Library::putMeasured($ffi, $qy, 'rm_measured_f32');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured_f32');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured_f32');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured_f32');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_projected_load_f32_u($cQy, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_projected_load_f32_propagate. */
    public static function projectedLoadF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 5, 'value');
        Library::needCount($stdDev, 5, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[2]');
        $outDev = $ffi->new('float[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('float[10]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_projected_load_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 10),
        );
    }
    /** Call rm_frame_timoshenko_global_stiffness_u. */
    public static function timoshenkoGlobalStiffnessU(Measured $e, Measured $g, Measured $a, Measured $a_shear, Measured $i, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cG = Library::putMeasured($ffi, $g, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cA_shear = Library::putMeasured($ffi, $a_shear, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_global_stiffness_u($cE, $cG, $cA, $cA_shear, $cI, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_timoshenko_global_stiffness_propagate. */
    public static function timoshenkoGlobalStiffnessPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 9, 'value');
        Library::needCount($stdDev, 9, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[36]');
        $outDev = $ffi->new('double[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('double[324]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_global_stiffness_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 324),
        );
    }
    /** Call rm_frame_timoshenko_global_stiffness_f32_u. */
    public static function timoshenkoGlobalStiffnessF32U(Measured $e, Measured $g, Measured $a, Measured $a_shear, Measured $i, Measured $s0, Measured $s1, Measured $t0, Measured $t1): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cG = Library::putMeasured($ffi, $g, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cA_shear = Library::putMeasured($ffi, $a_shear, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cS0 = Library::putMeasured($ffi, $s0, 'rm_measured_f32');
        $cS1 = Library::putMeasured($ffi, $s1, 'rm_measured_f32');
        $cT0 = Library::putMeasured($ffi, $t0, 'rm_measured_f32');
        $cT1 = Library::putMeasured($ffi, $t1, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_global_stiffness_f32_u($cE, $cG, $cA, $cA_shear, $cI, $cS0, $cS1, $cT0, $cT1, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 36);
    }
    /** Call rm_frame_timoshenko_global_stiffness_f32_propagate. */
    public static function timoshenkoGlobalStiffnessF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 9, 'value');
        Library::needCount($stdDev, 9, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[36]');
        $outDev = $ffi->new('float[36]');
        $outNote = $ffi->new('int32_t[36]');
        $outGrad = $ffi->new('float[324]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_timoshenko_global_stiffness_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 36),
            Library::takeFloats($outDev, 36),
            Library::takeInts($outNote, 36),
            Library::takeFloats($outGrad, 324),
        );
    }
    /** Call rm_frame_released_fixed_end_u. */
    public static function releasedFixedEndU(Measured $l, Measured $f0, Measured $f1, Measured $f2, Measured $f3, Measured $f4, Measured $f5, int $release): array
    {
        $ffi = Library::open();
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cF0 = Library::putMeasured($ffi, $f0, 'rm_measured');
        $cF1 = Library::putMeasured($ffi, $f1, 'rm_measured');
        $cF2 = Library::putMeasured($ffi, $f2, 'rm_measured');
        $cF3 = Library::putMeasured($ffi, $f3, 'rm_measured');
        $cF4 = Library::putMeasured($ffi, $f4, 'rm_measured');
        $cF5 = Library::putMeasured($ffi, $f5, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_fixed_end_u($cL, $cF0, $cF1, $cF2, $cF3, $cF4, $cF5, $release, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_released_fixed_end_propagate. */
    public static function releasedFixedEndPropagate(array $value, array $stdDev, ?array $corr, int $release): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 7, 'value');
        Library::needCount($stdDev, 7, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[6]');
        $outDev = $ffi->new('double[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('double[42]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_fixed_end_propagate($cValue, $cDev, $cCorr, $release, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 42),
        );
    }
    /** Call rm_frame_released_fixed_end_f32_u. */
    public static function releasedFixedEndF32U(Measured $l, Measured $f0, Measured $f1, Measured $f2, Measured $f3, Measured $f4, Measured $f5, int $release): array
    {
        $ffi = Library::open();
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cF0 = Library::putMeasured($ffi, $f0, 'rm_measured_f32');
        $cF1 = Library::putMeasured($ffi, $f1, 'rm_measured_f32');
        $cF2 = Library::putMeasured($ffi, $f2, 'rm_measured_f32');
        $cF3 = Library::putMeasured($ffi, $f3, 'rm_measured_f32');
        $cF4 = Library::putMeasured($ffi, $f4, 'rm_measured_f32');
        $cF5 = Library::putMeasured($ffi, $f5, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_fixed_end_f32_u($cL, $cF0, $cF1, $cF2, $cF3, $cF4, $cF5, $release, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_released_fixed_end_f32_propagate. */
    public static function releasedFixedEndF32Propagate(array $value, array $stdDev, ?array $corr, int $release): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 7, 'value');
        Library::needCount($stdDev, 7, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[6]');
        $outDev = $ffi->new('float[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('float[42]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_released_fixed_end_f32_propagate($cValue, $cDev, $cCorr, $release, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 42),
        );
    }
    /** Call rm_frame_spring_fixed_end_u. */
    public static function springFixedEndU(Measured $e, Measured $i, Measured $l, Measured $k1, Measured $k2, Measured $f0, Measured $f1, Measured $f2, Measured $f3, Measured $f4, Measured $f5): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cK1 = Library::putMeasured($ffi, $k1, 'rm_measured');
        $cK2 = Library::putMeasured($ffi, $k2, 'rm_measured');
        $cF0 = Library::putMeasured($ffi, $f0, 'rm_measured');
        $cF1 = Library::putMeasured($ffi, $f1, 'rm_measured');
        $cF2 = Library::putMeasured($ffi, $f2, 'rm_measured');
        $cF3 = Library::putMeasured($ffi, $f3, 'rm_measured');
        $cF4 = Library::putMeasured($ffi, $f4, 'rm_measured');
        $cF5 = Library::putMeasured($ffi, $f5, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_fixed_end_u($cE, $cI, $cL, $cK1, $cK2, $cF0, $cF1, $cF2, $cF3, $cF4, $cF5, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_spring_fixed_end_propagate. */
    public static function springFixedEndPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 11, 'value');
        Library::needCount($stdDev, 11, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[6]');
        $outDev = $ffi->new('double[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('double[66]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_fixed_end_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 66),
        );
    }
    /** Call rm_frame_spring_fixed_end_f32_u. */
    public static function springFixedEndF32U(Measured $e, Measured $i, Measured $l, Measured $k1, Measured $k2, Measured $f0, Measured $f1, Measured $f2, Measured $f3, Measured $f4, Measured $f5): array
    {
        $ffi = Library::open();
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cK1 = Library::putMeasured($ffi, $k1, 'rm_measured_f32');
        $cK2 = Library::putMeasured($ffi, $k2, 'rm_measured_f32');
        $cF0 = Library::putMeasured($ffi, $f0, 'rm_measured_f32');
        $cF1 = Library::putMeasured($ffi, $f1, 'rm_measured_f32');
        $cF2 = Library::putMeasured($ffi, $f2, 'rm_measured_f32');
        $cF3 = Library::putMeasured($ffi, $f3, 'rm_measured_f32');
        $cF4 = Library::putMeasured($ffi, $f4, 'rm_measured_f32');
        $cF5 = Library::putMeasured($ffi, $f5, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[6]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_fixed_end_f32_u($cE, $cI, $cL, $cK1, $cK2, $cF0, $cF1, $cF2, $cF3, $cF4, $cF5, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 6);
    }
    /** Call rm_frame_spring_fixed_end_f32_propagate. */
    public static function springFixedEndF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 11, 'value');
        Library::needCount($stdDev, 11, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[6]');
        $outDev = $ffi->new('float[6]');
        $outNote = $ffi->new('int32_t[6]');
        $outGrad = $ffi->new('float[66]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_spring_fixed_end_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 6),
            Library::takeFloats($outDev, 6),
            Library::takeInts($outNote, 6),
            Library::takeFloats($outGrad, 66),
        );
    }
    /** Call rm_frame_section_forces_u. */
    public static function sectionForcesU(Measured $q0, Measured $q1, Measured $q2, Measured $q3, Measured $q4, Measured $q5, Measured $w, Measured $n, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cQ0 = Library::putMeasured($ffi, $q0, 'rm_measured');
        $cQ1 = Library::putMeasured($ffi, $q1, 'rm_measured');
        $cQ2 = Library::putMeasured($ffi, $q2, 'rm_measured');
        $cQ3 = Library::putMeasured($ffi, $q3, 'rm_measured');
        $cQ4 = Library::putMeasured($ffi, $q4, 'rm_measured');
        $cQ5 = Library::putMeasured($ffi, $q5, 'rm_measured');
        $cW = Library::putMeasured($ffi, $w, 'rm_measured');
        $cN = Library::putMeasured($ffi, $n, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_u($cQ0, $cQ1, $cQ2, $cQ3, $cQ4, $cQ5, $cW, $cN, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 3);
    }
    /** Call rm_frame_section_forces_propagate. */
    public static function sectionForcesPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 10, 'value');
        Library::needCount($stdDev, 10, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[3]');
        $outDev = $ffi->new('double[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('double[30]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 3),
            Library::takeFloats($outDev, 3),
            Library::takeInts($outNote, 3),
            Library::takeFloats($outGrad, 30),
        );
    }
    /** Call rm_frame_section_forces_f32_u. */
    public static function sectionForcesF32U(Measured $q0, Measured $q1, Measured $q2, Measured $q3, Measured $q4, Measured $q5, Measured $w, Measured $n, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cQ0 = Library::putMeasured($ffi, $q0, 'rm_measured_f32');
        $cQ1 = Library::putMeasured($ffi, $q1, 'rm_measured_f32');
        $cQ2 = Library::putMeasured($ffi, $q2, 'rm_measured_f32');
        $cQ3 = Library::putMeasured($ffi, $q3, 'rm_measured_f32');
        $cQ4 = Library::putMeasured($ffi, $q4, 'rm_measured_f32');
        $cQ5 = Library::putMeasured($ffi, $q5, 'rm_measured_f32');
        $cW = Library::putMeasured($ffi, $w, 'rm_measured_f32');
        $cN = Library::putMeasured($ffi, $n, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_f32_u($cQ0, $cQ1, $cQ2, $cQ3, $cQ4, $cQ5, $cW, $cN, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 3);
    }
    /** Call rm_frame_section_forces_f32_propagate. */
    public static function sectionForcesF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 10, 'value');
        Library::needCount($stdDev, 10, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[3]');
        $outDev = $ffi->new('float[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('float[30]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 3),
            Library::takeFloats($outDev, 3),
            Library::takeInts($outNote, 3),
            Library::takeFloats($outGrad, 30),
        );
    }
    /** Call rm_frame_section_deflection_u. */
    public static function sectionDeflectionU(Measured $d0, Measured $d1, Measured $d2, Measured $d3, Measured $d4, Measured $d5, Measured $e, Measured $i, Measured $w, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cD0 = Library::putMeasured($ffi, $d0, 'rm_measured');
        $cD1 = Library::putMeasured($ffi, $d1, 'rm_measured');
        $cD2 = Library::putMeasured($ffi, $d2, 'rm_measured');
        $cD3 = Library::putMeasured($ffi, $d3, 'rm_measured');
        $cD4 = Library::putMeasured($ffi, $d4, 'rm_measured');
        $cD5 = Library::putMeasured($ffi, $d5, 'rm_measured');
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cW = Library::putMeasured($ffi, $w, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_u($cD0, $cD1, $cD2, $cD3, $cD4, $cD5, $cE, $cI, $cW, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_section_deflection_propagate. */
    public static function sectionDeflectionPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 11, 'value');
        Library::needCount($stdDev, 11, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[2]');
        $outDev = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[22]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 22),
        );
    }
    /** Call rm_frame_section_deflection_f32_u. */
    public static function sectionDeflectionF32U(Measured $d0, Measured $d1, Measured $d2, Measured $d3, Measured $d4, Measured $d5, Measured $e, Measured $i, Measured $w, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cD0 = Library::putMeasured($ffi, $d0, 'rm_measured_f32');
        $cD1 = Library::putMeasured($ffi, $d1, 'rm_measured_f32');
        $cD2 = Library::putMeasured($ffi, $d2, 'rm_measured_f32');
        $cD3 = Library::putMeasured($ffi, $d3, 'rm_measured_f32');
        $cD4 = Library::putMeasured($ffi, $d4, 'rm_measured_f32');
        $cD5 = Library::putMeasured($ffi, $d5, 'rm_measured_f32');
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cW = Library::putMeasured($ffi, $w, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_f32_u($cD0, $cD1, $cD2, $cD3, $cD4, $cD5, $cE, $cI, $cW, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_section_deflection_f32_propagate. */
    public static function sectionDeflectionF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 11, 'value');
        Library::needCount($stdDev, 11, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[2]');
        $outDev = $ffi->new('float[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('float[22]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 22),
        );
    }
    /** Call rm_frame_section_forces_point_u. */
    public static function sectionForcesPointU(Measured $q0, Measured $q1, Measured $q2, Measured $q3, Measured $q4, Measured $q5, Measured $p, Measured $a, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cQ0 = Library::putMeasured($ffi, $q0, 'rm_measured');
        $cQ1 = Library::putMeasured($ffi, $q1, 'rm_measured');
        $cQ2 = Library::putMeasured($ffi, $q2, 'rm_measured');
        $cQ3 = Library::putMeasured($ffi, $q3, 'rm_measured');
        $cQ4 = Library::putMeasured($ffi, $q4, 'rm_measured');
        $cQ5 = Library::putMeasured($ffi, $q5, 'rm_measured');
        $cP = Library::putMeasured($ffi, $p, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_point_u($cQ0, $cQ1, $cQ2, $cQ3, $cQ4, $cQ5, $cP, $cA, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 3);
    }
    /** Call rm_frame_section_forces_point_propagate. */
    public static function sectionForcesPointPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 10, 'value');
        Library::needCount($stdDev, 10, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[3]');
        $outDev = $ffi->new('double[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('double[30]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_point_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 3),
            Library::takeFloats($outDev, 3),
            Library::takeInts($outNote, 3),
            Library::takeFloats($outGrad, 30),
        );
    }
    /** Call rm_frame_section_forces_point_f32_u. */
    public static function sectionForcesPointF32U(Measured $q0, Measured $q1, Measured $q2, Measured $q3, Measured $q4, Measured $q5, Measured $p, Measured $a, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cQ0 = Library::putMeasured($ffi, $q0, 'rm_measured_f32');
        $cQ1 = Library::putMeasured($ffi, $q1, 'rm_measured_f32');
        $cQ2 = Library::putMeasured($ffi, $q2, 'rm_measured_f32');
        $cQ3 = Library::putMeasured($ffi, $q3, 'rm_measured_f32');
        $cQ4 = Library::putMeasured($ffi, $q4, 'rm_measured_f32');
        $cQ5 = Library::putMeasured($ffi, $q5, 'rm_measured_f32');
        $cP = Library::putMeasured($ffi, $p, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_point_f32_u($cQ0, $cQ1, $cQ2, $cQ3, $cQ4, $cQ5, $cP, $cA, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 3);
    }
    /** Call rm_frame_section_forces_point_f32_propagate. */
    public static function sectionForcesPointF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 10, 'value');
        Library::needCount($stdDev, 10, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[3]');
        $outDev = $ffi->new('float[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('float[30]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_point_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 3),
            Library::takeFloats($outDev, 3),
            Library::takeInts($outNote, 3),
            Library::takeFloats($outGrad, 30),
        );
    }
    /** Call rm_frame_section_forces_couple_u. */
    public static function sectionForcesCoupleU(Measured $q0, Measured $q1, Measured $q2, Measured $q3, Measured $q4, Measured $q5, Measured $m, Measured $a, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cQ0 = Library::putMeasured($ffi, $q0, 'rm_measured');
        $cQ1 = Library::putMeasured($ffi, $q1, 'rm_measured');
        $cQ2 = Library::putMeasured($ffi, $q2, 'rm_measured');
        $cQ3 = Library::putMeasured($ffi, $q3, 'rm_measured');
        $cQ4 = Library::putMeasured($ffi, $q4, 'rm_measured');
        $cQ5 = Library::putMeasured($ffi, $q5, 'rm_measured');
        $cM = Library::putMeasured($ffi, $m, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_couple_u($cQ0, $cQ1, $cQ2, $cQ3, $cQ4, $cQ5, $cM, $cA, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 3);
    }
    /** Call rm_frame_section_forces_couple_propagate. */
    public static function sectionForcesCouplePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 10, 'value');
        Library::needCount($stdDev, 10, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[3]');
        $outDev = $ffi->new('double[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('double[30]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_couple_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 3),
            Library::takeFloats($outDev, 3),
            Library::takeInts($outNote, 3),
            Library::takeFloats($outGrad, 30),
        );
    }
    /** Call rm_frame_section_forces_couple_f32_u. */
    public static function sectionForcesCoupleF32U(Measured $q0, Measured $q1, Measured $q2, Measured $q3, Measured $q4, Measured $q5, Measured $m, Measured $a, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cQ0 = Library::putMeasured($ffi, $q0, 'rm_measured_f32');
        $cQ1 = Library::putMeasured($ffi, $q1, 'rm_measured_f32');
        $cQ2 = Library::putMeasured($ffi, $q2, 'rm_measured_f32');
        $cQ3 = Library::putMeasured($ffi, $q3, 'rm_measured_f32');
        $cQ4 = Library::putMeasured($ffi, $q4, 'rm_measured_f32');
        $cQ5 = Library::putMeasured($ffi, $q5, 'rm_measured_f32');
        $cM = Library::putMeasured($ffi, $m, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_couple_f32_u($cQ0, $cQ1, $cQ2, $cQ3, $cQ4, $cQ5, $cM, $cA, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 3);
    }
    /** Call rm_frame_section_forces_couple_f32_propagate. */
    public static function sectionForcesCoupleF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 10, 'value');
        Library::needCount($stdDev, 10, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[3]');
        $outDev = $ffi->new('float[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('float[30]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_couple_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 3),
            Library::takeFloats($outDev, 3),
            Library::takeInts($outNote, 3),
            Library::takeFloats($outGrad, 30),
        );
    }
    /** Call rm_frame_section_forces_linear_u. */
    public static function sectionForcesLinearU(Measured $q0, Measured $q1, Measured $q2, Measured $q3, Measured $q4, Measured $q5, Measured $w1, Measured $w2, Measured $a, Measured $b, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cQ0 = Library::putMeasured($ffi, $q0, 'rm_measured');
        $cQ1 = Library::putMeasured($ffi, $q1, 'rm_measured');
        $cQ2 = Library::putMeasured($ffi, $q2, 'rm_measured');
        $cQ3 = Library::putMeasured($ffi, $q3, 'rm_measured');
        $cQ4 = Library::putMeasured($ffi, $q4, 'rm_measured');
        $cQ5 = Library::putMeasured($ffi, $q5, 'rm_measured');
        $cW1 = Library::putMeasured($ffi, $w1, 'rm_measured');
        $cW2 = Library::putMeasured($ffi, $w2, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cB = Library::putMeasured($ffi, $b, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_linear_u($cQ0, $cQ1, $cQ2, $cQ3, $cQ4, $cQ5, $cW1, $cW2, $cA, $cB, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 3);
    }
    /** Call rm_frame_section_forces_linear_propagate. */
    public static function sectionForcesLinearPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 12, 'value');
        Library::needCount($stdDev, 12, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[3]');
        $outDev = $ffi->new('double[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('double[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_linear_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 3),
            Library::takeFloats($outDev, 3),
            Library::takeInts($outNote, 3),
            Library::takeFloats($outGrad, 36),
        );
    }
    /** Call rm_frame_section_forces_linear_f32_u. */
    public static function sectionForcesLinearF32U(Measured $q0, Measured $q1, Measured $q2, Measured $q3, Measured $q4, Measured $q5, Measured $w1, Measured $w2, Measured $a, Measured $b, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cQ0 = Library::putMeasured($ffi, $q0, 'rm_measured_f32');
        $cQ1 = Library::putMeasured($ffi, $q1, 'rm_measured_f32');
        $cQ2 = Library::putMeasured($ffi, $q2, 'rm_measured_f32');
        $cQ3 = Library::putMeasured($ffi, $q3, 'rm_measured_f32');
        $cQ4 = Library::putMeasured($ffi, $q4, 'rm_measured_f32');
        $cQ5 = Library::putMeasured($ffi, $q5, 'rm_measured_f32');
        $cW1 = Library::putMeasured($ffi, $w1, 'rm_measured_f32');
        $cW2 = Library::putMeasured($ffi, $w2, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cB = Library::putMeasured($ffi, $b, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[3]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_linear_f32_u($cQ0, $cQ1, $cQ2, $cQ3, $cQ4, $cQ5, $cW1, $cW2, $cA, $cB, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 3);
    }
    /** Call rm_frame_section_forces_linear_f32_propagate. */
    public static function sectionForcesLinearF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 12, 'value');
        Library::needCount($stdDev, 12, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[3]');
        $outDev = $ffi->new('float[3]');
        $outNote = $ffi->new('int32_t[3]');
        $outGrad = $ffi->new('float[36]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_forces_linear_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 3),
            Library::takeFloats($outDev, 3),
            Library::takeInts($outNote, 3),
            Library::takeFloats($outGrad, 36),
        );
    }
    /** Call rm_frame_section_deflection_point_u. */
    public static function sectionDeflectionPointU(Measured $d0, Measured $d1, Measured $d2, Measured $d3, Measured $d4, Measured $d5, Measured $e, Measured $i, Measured $p, Measured $a, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cD0 = Library::putMeasured($ffi, $d0, 'rm_measured');
        $cD1 = Library::putMeasured($ffi, $d1, 'rm_measured');
        $cD2 = Library::putMeasured($ffi, $d2, 'rm_measured');
        $cD3 = Library::putMeasured($ffi, $d3, 'rm_measured');
        $cD4 = Library::putMeasured($ffi, $d4, 'rm_measured');
        $cD5 = Library::putMeasured($ffi, $d5, 'rm_measured');
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cP = Library::putMeasured($ffi, $p, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_point_u($cD0, $cD1, $cD2, $cD3, $cD4, $cD5, $cE, $cI, $cP, $cA, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_section_deflection_point_propagate. */
    public static function sectionDeflectionPointPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 12, 'value');
        Library::needCount($stdDev, 12, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[2]');
        $outDev = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[24]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_point_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 24),
        );
    }
    /** Call rm_frame_section_deflection_point_f32_u. */
    public static function sectionDeflectionPointF32U(Measured $d0, Measured $d1, Measured $d2, Measured $d3, Measured $d4, Measured $d5, Measured $e, Measured $i, Measured $p, Measured $a, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cD0 = Library::putMeasured($ffi, $d0, 'rm_measured_f32');
        $cD1 = Library::putMeasured($ffi, $d1, 'rm_measured_f32');
        $cD2 = Library::putMeasured($ffi, $d2, 'rm_measured_f32');
        $cD3 = Library::putMeasured($ffi, $d3, 'rm_measured_f32');
        $cD4 = Library::putMeasured($ffi, $d4, 'rm_measured_f32');
        $cD5 = Library::putMeasured($ffi, $d5, 'rm_measured_f32');
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cP = Library::putMeasured($ffi, $p, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_point_f32_u($cD0, $cD1, $cD2, $cD3, $cD4, $cD5, $cE, $cI, $cP, $cA, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_section_deflection_point_f32_propagate. */
    public static function sectionDeflectionPointF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 12, 'value');
        Library::needCount($stdDev, 12, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[2]');
        $outDev = $ffi->new('float[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('float[24]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_point_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 24),
        );
    }
    /** Call rm_frame_section_deflection_couple_u. */
    public static function sectionDeflectionCoupleU(Measured $d0, Measured $d1, Measured $d2, Measured $d3, Measured $d4, Measured $d5, Measured $e, Measured $i, Measured $m, Measured $a, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cD0 = Library::putMeasured($ffi, $d0, 'rm_measured');
        $cD1 = Library::putMeasured($ffi, $d1, 'rm_measured');
        $cD2 = Library::putMeasured($ffi, $d2, 'rm_measured');
        $cD3 = Library::putMeasured($ffi, $d3, 'rm_measured');
        $cD4 = Library::putMeasured($ffi, $d4, 'rm_measured');
        $cD5 = Library::putMeasured($ffi, $d5, 'rm_measured');
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cM = Library::putMeasured($ffi, $m, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_couple_u($cD0, $cD1, $cD2, $cD3, $cD4, $cD5, $cE, $cI, $cM, $cA, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_section_deflection_couple_propagate. */
    public static function sectionDeflectionCouplePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 12, 'value');
        Library::needCount($stdDev, 12, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[2]');
        $outDev = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[24]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_couple_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 24),
        );
    }
    /** Call rm_frame_section_deflection_couple_f32_u. */
    public static function sectionDeflectionCoupleF32U(Measured $d0, Measured $d1, Measured $d2, Measured $d3, Measured $d4, Measured $d5, Measured $e, Measured $i, Measured $m, Measured $a, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cD0 = Library::putMeasured($ffi, $d0, 'rm_measured_f32');
        $cD1 = Library::putMeasured($ffi, $d1, 'rm_measured_f32');
        $cD2 = Library::putMeasured($ffi, $d2, 'rm_measured_f32');
        $cD3 = Library::putMeasured($ffi, $d3, 'rm_measured_f32');
        $cD4 = Library::putMeasured($ffi, $d4, 'rm_measured_f32');
        $cD5 = Library::putMeasured($ffi, $d5, 'rm_measured_f32');
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cM = Library::putMeasured($ffi, $m, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_couple_f32_u($cD0, $cD1, $cD2, $cD3, $cD4, $cD5, $cE, $cI, $cM, $cA, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_section_deflection_couple_f32_propagate. */
    public static function sectionDeflectionCoupleF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 12, 'value');
        Library::needCount($stdDev, 12, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[2]');
        $outDev = $ffi->new('float[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('float[24]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_couple_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 24),
        );
    }
    /** Call rm_frame_section_deflection_linear_u. */
    public static function sectionDeflectionLinearU(Measured $d0, Measured $d1, Measured $d2, Measured $d3, Measured $d4, Measured $d5, Measured $e, Measured $i, Measured $w1, Measured $w2, Measured $a, Measured $b, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cD0 = Library::putMeasured($ffi, $d0, 'rm_measured');
        $cD1 = Library::putMeasured($ffi, $d1, 'rm_measured');
        $cD2 = Library::putMeasured($ffi, $d2, 'rm_measured');
        $cD3 = Library::putMeasured($ffi, $d3, 'rm_measured');
        $cD4 = Library::putMeasured($ffi, $d4, 'rm_measured');
        $cD5 = Library::putMeasured($ffi, $d5, 'rm_measured');
        $cE = Library::putMeasured($ffi, $e, 'rm_measured');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured');
        $cW1 = Library::putMeasured($ffi, $w1, 'rm_measured');
        $cW2 = Library::putMeasured($ffi, $w2, 'rm_measured');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured');
        $cB = Library::putMeasured($ffi, $b, 'rm_measured');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured');
        $cOut = $ffi->new('rm_measured_out[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_linear_u($cD0, $cD1, $cD2, $cD3, $cD4, $cD5, $cE, $cI, $cW1, $cW2, $cA, $cB, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_section_deflection_linear_propagate. */
    public static function sectionDeflectionLinearPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 14, 'value');
        Library::needCount($stdDev, 14, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'double');
        $cDev = Library::putFloats($ffi, $stdDev, 'double');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'double');
        $outValue = $ffi->new('double[2]');
        $outDev = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[28]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_linear_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 28),
        );
    }
    /** Call rm_frame_section_deflection_linear_f32_u. */
    public static function sectionDeflectionLinearF32U(Measured $d0, Measured $d1, Measured $d2, Measured $d3, Measured $d4, Measured $d5, Measured $e, Measured $i, Measured $w1, Measured $w2, Measured $a, Measured $b, Measured $l, Measured $x): array
    {
        $ffi = Library::open();
        $cD0 = Library::putMeasured($ffi, $d0, 'rm_measured_f32');
        $cD1 = Library::putMeasured($ffi, $d1, 'rm_measured_f32');
        $cD2 = Library::putMeasured($ffi, $d2, 'rm_measured_f32');
        $cD3 = Library::putMeasured($ffi, $d3, 'rm_measured_f32');
        $cD4 = Library::putMeasured($ffi, $d4, 'rm_measured_f32');
        $cD5 = Library::putMeasured($ffi, $d5, 'rm_measured_f32');
        $cE = Library::putMeasured($ffi, $e, 'rm_measured_f32');
        $cI = Library::putMeasured($ffi, $i, 'rm_measured_f32');
        $cW1 = Library::putMeasured($ffi, $w1, 'rm_measured_f32');
        $cW2 = Library::putMeasured($ffi, $w2, 'rm_measured_f32');
        $cA = Library::putMeasured($ffi, $a, 'rm_measured_f32');
        $cB = Library::putMeasured($ffi, $b, 'rm_measured_f32');
        $cL = Library::putMeasured($ffi, $l, 'rm_measured_f32');
        $cX = Library::putMeasured($ffi, $x, 'rm_measured_f32');
        $cOut = $ffi->new('rm_measured_out_f32[2]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_linear_f32_u($cD0, $cD1, $cD2, $cD3, $cD4, $cD5, $cE, $cI, $cW1, $cW2, $cA, $cB, $cL, $cX, $cOut, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return Library::takeMeasured($cOut, 2);
    }
    /** Call rm_frame_section_deflection_linear_f32_propagate. */
    public static function sectionDeflectionLinearF32Propagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        $ffi = Library::open();
        Library::needCount($value, 14, 'value');
        Library::needCount($stdDev, 14, 'stdDev');
        $cValue = Library::putFloats($ffi, $value, 'float');
        $cDev = Library::putFloats($ffi, $stdDev, 'float');
        $cCorr = $corr === null ? null : Library::putFloats($ffi, $corr, 'float');
        $outValue = $ffi->new('float[2]');
        $outDev = $ffi->new('float[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('float[28]');
        $detail = $ffi->new('rm_frame_error_detail');
        $status = $ffi->rm_frame_section_deflection_linear_f32_propagate($cValue, $cDev, $cCorr, $outValue, $outDev, $outNote, $outGrad, \FFI::addr($detail));
        Library::check($ffi, $status, $detail);
        return new PropagateResult(
            Library::takeFloats($outValue, 2),
            Library::takeFloats($outDev, 2),
            Library::takeInts($outNote, 2),
            Library::takeFloats($outGrad, 28),
        );
    }
}
