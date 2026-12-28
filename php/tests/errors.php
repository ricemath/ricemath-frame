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

$version = Frame::version();
if ($version === '') {
    fail('version is empty');
}
$name = Frame::errorKindName(1);
if ($name !== 'invalid_input') {
    fail('error kind name ' . $name);
}
if (Frame::errorKind(513) !== 1) {
    fail('error kind of 513');
}
$note = Frame::noteText(0);
if ($note === '') {
    fail('note text is empty');
}
try {
    Frame::fefUniform(1.0, -1.0);
    fail('bad length did not throw');
} catch (FrameException $error) {
    if ($error->kind !== ErrorKind::InvalidInput || $error->field !== 'l') {
        fail('bad length kind ' . $error->kind->name . ' field ' . $error->field);
    }
    if ($error->reason === '') {
        fail('bad length has no reason');
    }
}
$good = Frame::fefUniformU(new Measured(-2.0, 0.0), new Measured(3.0, 0.1));
if (count($good) !== 6) {
    fail('uncertain result count');
}
if ($good[1]->note !== 0) {
    fail('uncertain note ' . $good[1]->note);
}
if (abs($good[1]->value - 3.0) > 1e-9) {
    fail('uncertain value ' . $good[1]->value);
}
try {
    Frame::fefUniformU(new Measured(-2.0, 0.0), new Measured(3.0, -1.0));
    fail('bad standard deviation did not throw');
} catch (FrameException $error) {
    if ($error->kind !== ErrorKind::BadStdDev) {
        fail('bad standard deviation kind ' . $error->kind->name);
    }
}
echo "errors ok\n";
