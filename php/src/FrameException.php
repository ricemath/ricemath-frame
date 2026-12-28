<?php

declare(strict_types=1);

namespace RiceMath\Frame;

enum ErrorKind: int
{
    case InvalidInput = 1;
    case Unstable = 2;
    case NoValue = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case BadStdDev = 7;
    case BadCorrelation = 8;
    case Unavailable = 9;
}

class FrameException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $code,
        public readonly int $set,
        public readonly int $expected,
        public readonly int $found,
        public readonly int $index,
        public readonly float $expectedValue,
        public readonly float $foundValue,
        public readonly string $field,
        public readonly string $reason,
    ) {
        parent::__construct($kind->name . ': ' . $field . ': ' . $reason);
    }

    public static function make(ErrorKind $kind, string $field, string $reason): self
    {
        return new self($kind, $kind->value, 0, 0, 0, 0, 0.0, 0.0, $field, $reason);
    }
}

readonly class Measured
{
    public function __construct(public float $value, public float $stdDev)
    {
    }
}

readonly class MeasuredOut
{
    public function __construct(public float $value, public float $stdDev, public int $note)
    {
    }
}

readonly class PropagateResult
{
    /**
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<int> $note
     * @param list<float> $grad
     */
    public function __construct(
        public array $value,
        public array $stdDev,
        public array $note,
        public array $grad,
    ) {
    }
}
