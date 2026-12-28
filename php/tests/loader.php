<?php

declare(strict_types=1);

namespace RiceMath\Frame;

require dirname(__DIR__) . '/src/bootstrap.php';

error_reporting(E_ALL);

function fail(string $message): void
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

$mode = $argv[1] ?? 'ok';
if ($mode === 'missing') {
    try {
        Frame::version();
        fail('missing library did not throw');
    } catch (FrameException $error) {
        $text = $error->reason;
        $lib = dirname(__DIR__) . '/lib';
        if (!str_contains($text, 'Tried:')) {
            fail('exception does not list the tries');
        }
        if (!str_contains($text, (string) getenv('RICEMATH_FRAME_LIB'))) {
            fail('exception omits RICEMATH_FRAME_LIB');
        }
        if (!str_contains($text, $lib)) {
            fail('exception omits php/lib');
        }
        if (!str_contains($text, 'libricemath_frame_capi.so')) {
            fail('exception omits the system library name');
        }
        echo "loader missing ok\n";
        exit(0);
    }
}
if (Frame::version() === '') {
    fail('version is empty');
}
echo "loader ok\n";
