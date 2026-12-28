<?php

declare(strict_types=1);

namespace RiceMath\Frame;

readonly class Bar
{
    public float $e;
    public float $area;

    public function __construct(public int $start, public int $end, int|float $e, int|float $area)
    {
        $this->e = (float) $e;
        $this->area = (float) $area;
    }
}

readonly class BarF32
{
    public float $e;
    public float $area;

    public function __construct(public int $start, public int $end, int|float $e, int|float $area)
    {
        $this->e = (float) $e;
        $this->area = (float) $area;
    }
}

readonly class Member
{
    public float $e;
    public float $area;
    public float $inertia;

    public function __construct(
        public int $start,
        public int $end,
        int|float $e,
        int|float $area,
        int|float $inertia,
        public int $release,
    ) {
        $this->e = (float) $e;
        $this->area = (float) $area;
        $this->inertia = (float) $inertia;
    }
}

readonly class MemberF32
{
    public float $e;
    public float $area;
    public float $inertia;

    public function __construct(
        public int $start,
        public int $end,
        int|float $e,
        int|float $area,
        int|float $inertia,
        public int $release,
    ) {
        $this->e = (float) $e;
        $this->area = (float) $area;
        $this->inertia = (float) $inertia;
    }
}

readonly class Support
{
    /** @param list<int> $fix @param list<int|float> $spring */
    public function __construct(public int $node, public array $fix, public array $spring)
    {
    }
}

readonly class SupportF32
{
    /** @param list<int> $fix @param list<int|float> $spring */
    public function __construct(public int $node, public array $fix, public array $spring)
    {
    }
}

readonly class NodalLoad
{
    /** @param list<int|float> $force */
    public function __construct(public int $node, public array $force)
    {
    }
}

readonly class NodalLoadF32
{
    /** @param list<int|float> $force */
    public function __construct(public int $node, public array $force)
    {
    }
}

readonly class MemberLoad
{
    /** @param list<int|float> $fef */
    public function __construct(public int $member, public array $fef)
    {
    }
}

readonly class MemberLoadF32
{
    /** @param list<int|float> $fef */
    public function __construct(public int $member, public array $fef)
    {
    }
}

readonly class Truss
{
    /**
     * @param list<int|float> $nodes
     * @param list<Bar> $bars
     * @param list<Support> $supports
     * @param list<NodalLoad> $loads
     */
    public function __construct(
        public array $nodes,
        public array $bars,
        public array $supports,
        public array $loads,
    ) {
    }
}

readonly class TrussF32
{
    /**
     * @param list<int|float> $nodes
     * @param list<BarF32> $bars
     * @param list<SupportF32> $supports
     * @param list<NodalLoadF32> $loads
     */
    public function __construct(
        public array $nodes,
        public array $bars,
        public array $supports,
        public array $loads,
    ) {
    }
}

readonly class FrameModel
{
    /**
     * @param list<int|float> $nodes
     * @param list<Member> $members
     * @param list<Support> $supports
     * @param list<NodalLoad> $loads
     * @param list<MemberLoad> $memberLoads
     */
    public function __construct(
        public array $nodes,
        public array $members,
        public array $supports,
        public array $loads,
        public array $memberLoads,
    ) {
    }
}

readonly class FrameF32
{
    /**
     * @param list<int|float> $nodes
     * @param list<MemberF32> $members
     * @param list<SupportF32> $supports
     * @param list<NodalLoadF32> $loads
     * @param list<MemberLoadF32> $memberLoads
     */
    public function __construct(
        public array $nodes,
        public array $members,
        public array $supports,
        public array $loads,
        public array $memberLoads,
    ) {
    }
}
