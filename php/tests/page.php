<?php

declare(strict_types=1);

error_reporting(E_ALL);

function fail(string $message): void
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

$text = file_get_contents(dirname(__DIR__) . '/README.md');
if ($text === false || $text === '') {
    fail('cannot read the PHP page');
}
if (str_contains($text, '<!-- package: in preparation -->')) {
    fail('the page still says the package is in preparation');
}
foreach (['## Release notes', '## Example', '<!-- functions:start -->', '<!-- functions:end -->', '| Function |'] as $need) {
    if (!str_contains($text, $need)) {
        fail('the page has no ' . $need);
    }
}
if (!str_contains($text, '**Languages:**')) {
    fail('the Languages line is missing');
}
if (str_contains($text, 'composer require ricemath/')) {
    fail('the page tells the user to require the package by that command');
}
echo "page ok\n";
