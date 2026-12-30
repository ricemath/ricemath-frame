<?php

declare(strict_types=1);

namespace RiceMath\Frame;

final class Library
{
    private static ?\FFI $ffi = null;

    private function __construct()
    {
    }

    public static function open(): \FFI
    {
        if (self::$ffi instanceof \FFI) {
            return self::$ffi;
        }
        $decl = file_get_contents(__DIR__ . '/declarations.h');
        if ($decl === false || $decl === '') {
            throw FrameException::make(ErrorKind::UnknownError, 'library', 'The C declarations file is missing.');
        }
        $tried = [];
        $env = getenv('RICEMATH_FRAME_LIB');
        if (is_string($env) && $env !== '') {
            $tried[] = $env;
        }
        $dir = dirname(__DIR__) . '/lib';
        foreach (['libricemath_frame_capi.so', 'libricemath_frame_capi.dylib', 'ricemath_frame_capi.dll'] as $name) {
            $tried[] = $dir . DIRECTORY_SEPARATOR . $name;
        }
        foreach (['libricemath_frame_capi.so', 'libricemath_frame_capi.dylib', 'ricemath_frame_capi.dll'] as $name) {
            $tried[] = $name . ' (system search)';
        }
        $errors = [];
        foreach ($tried as $path) {
            $load = str_ends_with($path, ' (system search)') ? substr($path, 0, -16) : $path;
            if (!str_ends_with($path, ' (system search)') && !is_file($path)) {
                $errors[] = $path . ' (file not found)';
                continue;
            }
            try {
                self::$ffi = \FFI::cdef($decl, $load);
                return self::$ffi;
            } catch (\Throwable $error) {
                $errors[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        $message = 'Cannot load the C library. Tried: ' . implode('; ', $errors);
        throw FrameException::make(ErrorKind::UnknownError, 'library', $message);
    }

    public static function check(\FFI $ffi, int $status, \FFI\CData $detail): void
    {
        if ($status === 0) {
            return;
        }
        $kindCode = (int) $ffi->rm_frame_error_kind($detail->code);
        $kind = ErrorKind::tryFrom($kindCode) ?? ErrorKind::UnknownError;
        throw new FrameException(
            $kind,
            (int) $detail->code,
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
            self::cString($ffi, $detail->field),
            self::cString($ffi, $detail->reason),
        );
    }

    public static function cString(\FFI $ffi, \FFI\CData $field): string
    {
        return \FFI::string($ffi->cast('char*', \FFI::addr($field)));
    }

    /** @param list<int|float> $values */
    public static function putFloats(\FFI $ffi, array $values, string $ctype): \FFI\CData
    {
        $count = count($values);
        if ($count === 0) {
            throw FrameException::make(ErrorKind::InvalidInput, 'array', 'The array is empty.');
        }
        $data = $ffi->new($ctype . '[' . $count . ']');
        $index = 0;
        foreach ($values as $value) {
            $data[$index] = (float) $value;
            $index++;
        }
        return $data;
    }

    /** @return list<float> */
    public static function takeFloats(\FFI\CData $data, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = (float) $data[$i];
        }
        return $out;
    }

    /** @return list<float> */
    public static function takeRows(\FFI\CData $data, int $rows, int $width): array
    {
        $out = [];
        for ($row = 0; $row < $rows; $row++) {
            for ($col = 0; $col < $width; $col++) {
                $out[] = (float) $data[$row][$col];
            }
        }
        return $out;
    }

    /** @return list<int> */
    public static function takeInts(\FFI\CData $data, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = (int) $data[$i];
        }
        return $out;
    }

    public static function putMeasured(\FFI $ffi, Measured $value, string $type): \FFI\CData
    {
        $data = $ffi->new($type);
        $data->value = $value->value;
        $data->std_dev = $value->stdDev;
        return $data;
    }

    /** @return list<MeasuredOut> */
    public static function takeMeasured(\FFI\CData $data, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $item = $data[$i];
            $out[] = new MeasuredOut((float) $item->value, (float) $item->std_dev, (int) $item->note);
        }
        return $out;
    }

    public static function needCount(array $values, int $count, string $field): void
    {
        if (count($values) !== $count) {
            $message = 'This array needs ' . $count . ' values.';
            throw FrameException::make(ErrorKind::InvalidInput, $field, $message);
        }
    }

    /** @param list<\FFI\CData> $keep */
    public static function packModel(\FFI $ffi, object $model, array &$keep): \FFI\CData
    {
        if ($model instanceof Truss) {
            return self::packTruss($ffi, $keep, false, $model->nodes, $model->bars, $model->supports, $model->loads);
        }
        if ($model instanceof TrussF32) {
            return self::packTruss($ffi, $keep, true, $model->nodes, $model->bars, $model->supports, $model->loads);
        }
        if ($model instanceof FrameModel) {
            return self::packFrame(
                $ffi,
                $keep,
                false,
                $model->nodes,
                $model->members,
                $model->supports,
                $model->loads,
                $model->memberLoads,
            );
        }
        if ($model instanceof FrameF32) {
            return self::packFrame(
                $ffi,
                $keep,
                true,
                $model->nodes,
                $model->members,
                $model->supports,
                $model->loads,
                $model->memberLoads,
            );
        }
        throw FrameException::make(ErrorKind::InvalidInput, 'model', 'The model class is not a frame or a truss.');
    }

    /**
     * @param list<\FFI\CData> $keep
     * @param list<int|float> $nodes
     * @param list<object> $bars
     * @param list<object> $supports
     * @param list<object> $loads
     */
    private static function packTruss(
        \FFI $ffi,
        array &$keep,
        bool $f32,
        array $nodes,
        array $bars,
        array $supports,
        array $loads,
    ): \FFI\CData {
        $struct = $ffi->new($f32 ? 'rm_frame_truss_f32' : 'rm_frame_truss');
        self::putNodes($ffi, $keep, $struct, $nodes, $f32 ? 'float' : 'double');
        self::putBars($ffi, $keep, $struct, $bars, $f32);
        self::putSupports($ffi, $keep, $struct, $supports, $f32);
        self::putLoads($ffi, $keep, $struct, $loads, $f32);
        return $struct;
    }

    /**
     * @param list<\FFI\CData> $keep
     * @param list<int|float> $nodes
     * @param list<object> $members
     * @param list<object> $supports
     * @param list<object> $loads
     * @param list<object> $memberLoads
     */
    private static function packFrame(
        \FFI $ffi,
        array &$keep,
        bool $f32,
        array $nodes,
        array $members,
        array $supports,
        array $loads,
        array $memberLoads,
    ): \FFI\CData {
        $struct = $ffi->new($f32 ? 'rm_frame_frame_f32' : 'rm_frame_frame');
        self::putNodes($ffi, $keep, $struct, $nodes, $f32 ? 'float' : 'double');
        self::putMembers($ffi, $keep, $struct, $members, $f32);
        self::putSupports($ffi, $keep, $struct, $supports, $f32);
        self::putLoads($ffi, $keep, $struct, $loads, $f32);
        self::putMemberLoads($ffi, $keep, $struct, $memberLoads, $f32);
        return $struct;
    }

    /** @param list<\FFI\CData> $keep @param list<int|float> $nodes */
    private static function putNodes(\FFI $ffi, array &$keep, \FFI\CData $struct, array $nodes, string $ctype): void
    {
        if (count($nodes) % 2 !== 0) {
            throw FrameException::make(ErrorKind::InvalidInput, 'nodes', 'Nodes need pairs of x and y.');
        }
        $count = intdiv(count($nodes), 2);
        if ($count === 0) {
            $struct->nodes = null;
            $struct->n_nodes = 0;
            return;
        }
        $data = $ffi->new($ctype . '[' . $count . '][2]');
        for ($i = 0; $i < $count; $i++) {
            $data[$i][0] = (float) $nodes[$i * 2];
            $data[$i][1] = (float) $nodes[$i * 2 + 1];
        }
        $struct->nodes = $ffi->cast($ctype . '(*)[2]', $data);
        $struct->n_nodes = $count;
        $keep[] = $data;
    }

    /** @param list<\FFI\CData> $keep @param list<object> $bars */
    private static function putBars(\FFI $ffi, array &$keep, \FFI\CData $struct, array $bars, bool $f32): void
    {
        $type = $f32 ? 'rm_frame_bar_f32' : 'rm_frame_bar';
        $count = count($bars);
        if ($count === 0) {
            $struct->bars = null;
            $struct->n_bars = 0;
            return;
        }
        $data = $ffi->new($type . '[' . $count . ']');
        foreach ($bars as $i => $bar) {
            $data[$i]->start = $bar->start;
            $data[$i]->end = $bar->end;
            $data[$i]->e = $bar->e;
            $data[$i]->area = $bar->area;
        }
        $struct->bars = $ffi->cast($type . '*', $data);
        $struct->n_bars = $count;
        $keep[] = $data;
    }

    /** @param list<\FFI\CData> $keep @param list<object> $members */
    private static function putMembers(\FFI $ffi, array &$keep, \FFI\CData $struct, array $members, bool $f32): void
    {
        $type = $f32 ? 'rm_frame_member_f32' : 'rm_frame_member';
        $count = count($members);
        if ($count === 0) {
            $struct->members = null;
            $struct->n_members = 0;
            return;
        }
        $data = $ffi->new($type . '[' . $count . ']');
        foreach ($members as $i => $member) {
            $data[$i]->start = $member->start;
            $data[$i]->end = $member->end;
            $data[$i]->e = $member->e;
            $data[$i]->area = $member->area;
            $data[$i]->inertia = $member->inertia;
            $data[$i]->release = $member->release;
        }
        $struct->members = $ffi->cast($type . '*', $data);
        $struct->n_members = $count;
        $keep[] = $data;
    }

    /** @param list<\FFI\CData> $keep @param list<object> $supports */
    private static function putSupports(\FFI $ffi, array &$keep, \FFI\CData $struct, array $supports, bool $f32): void
    {
        $type = $f32 ? 'rm_frame_support_f32' : 'rm_frame_support';
        $count = count($supports);
        if ($count === 0) {
            $struct->supports = null;
            $struct->n_supports = 0;
            return;
        }
        $data = $ffi->new($type . '[' . $count . ']');
        foreach ($supports as $i => $support) {
            self::needCount($support->fix, 3, 'fix');
            self::needCount($support->spring, 3, 'spring');
            $data[$i]->node = $support->node;
            for ($k = 0; $k < 3; $k++) {
                $data[$i]->fix[$k] = (int) $support->fix[$k];
                $data[$i]->spring[$k] = (float) $support->spring[$k];
            }
        }
        $struct->supports = $ffi->cast($type . '*', $data);
        $struct->n_supports = $count;
        $keep[] = $data;
    }

    /** @param list<\FFI\CData> $keep @param list<object> $loads */
    private static function putLoads(\FFI $ffi, array &$keep, \FFI\CData $struct, array $loads, bool $f32): void
    {
        $type = $f32 ? 'rm_frame_nodal_load_f32' : 'rm_frame_nodal_load';
        $count = count($loads);
        if ($count === 0) {
            $struct->loads = null;
            $struct->n_loads = 0;
            return;
        }
        $data = $ffi->new($type . '[' . $count . ']');
        foreach ($loads as $i => $load) {
            self::needCount($load->force, 3, 'force');
            $data[$i]->node = $load->node;
            for ($k = 0; $k < 3; $k++) {
                $data[$i]->force[$k] = (float) $load->force[$k];
            }
        }
        $struct->loads = $ffi->cast($type . '*', $data);
        $struct->n_loads = $count;
        $keep[] = $data;
    }

    /** @param list<\FFI\CData> $keep @param list<object> $loads */
    private static function putMemberLoads(\FFI $ffi, array &$keep, \FFI\CData $struct, array $loads, bool $f32): void
    {
        $type = $f32 ? 'rm_frame_member_load_f32' : 'rm_frame_member_load';
        $count = count($loads);
        if ($count === 0) {
            $struct->member_loads = null;
            $struct->n_member_loads = 0;
            return;
        }
        $data = $ffi->new($type . '[' . $count . ']');
        foreach ($loads as $i => $load) {
            self::needCount($load->fef, 6, 'fef');
            $data[$i]->member = $load->member;
            for ($k = 0; $k < 6; $k++) {
                $data[$i]->fef[$k] = (float) $load->fef[$k];
            }
        }
        $struct->member_loads = $ffi->cast($type . '*', $data);
        $struct->n_member_loads = $count;
        $keep[] = $data;
    }
}
