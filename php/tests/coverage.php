<?php

declare(strict_types=1);

error_reporting(E_ALL);

function fail(string $message): void
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

$root = dirname(__DIR__, 2);
$header = '';
foreach (['capi/include/ricemath_frame.h', 'capi/include/ricemath_frame_uncertain.h'] as $file) {
    $text = file_get_contents($root . '/' . $file);
    if ($text === false || $text === '') {
        fail('cannot read ' . $file);
    }
    $header .= $text;
}
preg_match_all('/\brm_frame_[A-Za-z0-9_]+(?=\s*\()/', $header, $found);
$names = array_values(array_unique($found[0]));
$extra = getenv('RICEMATH_FRAME_EXTRA_NAME');
if (is_string($extra) && $extra !== '') {
    $names[] = $extra;
}
if ($names === []) {
    fail('the headers list no functions');
}
$src = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $src .= (string) file_get_contents($file);
}
$skip = [];
$tsv = dirname(__DIR__) . '/not-in-this-package.tsv';
$lines = file($tsv, FILE_IGNORE_NEW_LINES);
if ($lines === false) {
    fail('cannot read not-in-this-package.tsv');
}
foreach ($lines as $line) {
    if ($line === '' || str_starts_with($line, '#')) {
        continue;
    }
    $parts = explode("\t", $line);
    if (count($parts) < 2 || $parts[0] === '' || $parts[1] === '') {
        fail('bad exclusion row: ' . $line);
    }
    $skip[$parts[0]] = true;
}
$missing = [];
foreach ($names as $name) {
    if (isset($skip[$name])) {
        continue;
    }
    if (!str_contains($src, '->' . $name . '(')) {
        $missing[] = $name;
    }
}
if ($missing !== []) {
    fail('missing PHP call: ' . implode(', ', $missing));
}
echo 'coverage ' . count($names) . " functions\n";
