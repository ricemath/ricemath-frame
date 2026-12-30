package com.ricemath.frame;

final class Models {
    private Models() { }
    static Native.Struct encode(Object value) {
        if (value instanceof Frame.Bar v) {
            return new Native.Struct("zzdd", new Object[] {v.start(), v.end(), v.e(), v.area()});
        }
        if (value instanceof Frame.BarF32 v) {
            return new Native.Struct("zzff", new Object[] {v.start(), v.end(), v.e(), v.area()});
        }
        if (value instanceof Frame.Member v) {
            return new Native.Struct("zzdddi", new Object[] {v.start(), v.end(), v.e(), v.area(), v.inertia(), v.release()});
        }
        if (value instanceof Frame.MemberF32 v) {
            return new Native.Struct("zzfffi", new Object[] {v.start(), v.end(), v.e(), v.area(), v.inertia(), v.release()});
        }
        if (value instanceof Frame.Support v) {
            Native.requireLength(v.fix(), 3, "fix");
            Native.requireLength(v.spring(), 3, "spring");
            return new Native.Struct("ziiiddd", new Object[] {v.node(), v.fix()[0], v.fix()[1], v.fix()[2], v.spring()[0], v.spring()[1], v.spring()[2]});
        }
        if (value instanceof Frame.SupportF32 v) {
            Native.requireLength(v.fix(), 3, "fix");
            Native.requireLength(v.spring(), 3, "spring");
            return new Native.Struct("ziiifff", new Object[] {v.node(), v.fix()[0], v.fix()[1], v.fix()[2], v.spring()[0], v.spring()[1], v.spring()[2]});
        }
        if (value instanceof Frame.NodalLoad v) {
            Native.requireLength(v.force(), 3, "force");
            return new Native.Struct("zddd", new Object[] {v.node(), v.force()[0], v.force()[1], v.force()[2]});
        }
        if (value instanceof Frame.NodalLoadF32 v) {
            Native.requireLength(v.force(), 3, "force");
            return new Native.Struct("zfff", new Object[] {v.node(), v.force()[0], v.force()[1], v.force()[2]});
        }
        if (value instanceof Frame.MemberLoad v) {
            Native.requireLength(v.fef(), 6, "fef");
            return new Native.Struct("zdddddd", new Object[] {v.member(), v.fef()[0], v.fef()[1], v.fef()[2], v.fef()[3], v.fef()[4], v.fef()[5]});
        }
        if (value instanceof Frame.MemberLoadF32 v) {
            Native.requireLength(v.fef(), 6, "fef");
            return new Native.Struct("zffffff", new Object[] {v.member(), v.fef()[0], v.fef()[1], v.fef()[2], v.fef()[3], v.fef()[4], v.fef()[5]});
        }
        if (value instanceof Frame.Truss v) {
            if (v.nodes().length % 2 != 0) throw new IllegalArgumentException("nodes must contain x,y pairs");
            return new Native.Struct("PzPzPzPz", new Object[] {v.nodes(), Long.valueOf(v.nodes().length / 2), v.bars(), Long.valueOf(v.bars().length), v.supports(), Long.valueOf(v.supports().length), v.loads(), Long.valueOf(v.loads().length)});
        }
        if (value instanceof Frame.TrussF32 v) {
            if (v.nodes().length % 2 != 0) throw new IllegalArgumentException("nodes must contain x,y pairs");
            return new Native.Struct("PzPzPzPz", new Object[] {v.nodes(), Long.valueOf(v.nodes().length / 2), v.bars(), Long.valueOf(v.bars().length), v.supports(), Long.valueOf(v.supports().length), v.loads(), Long.valueOf(v.loads().length)});
        }
        if (value instanceof Frame.FrameModel v) {
            if (v.nodes().length % 2 != 0) throw new IllegalArgumentException("nodes must contain x,y pairs");
            return new Native.Struct("PzPzPzPzPz", new Object[] {v.nodes(), Long.valueOf(v.nodes().length / 2), v.members(), Long.valueOf(v.members().length), v.supports(), Long.valueOf(v.supports().length), v.loads(), Long.valueOf(v.loads().length), v.memberLoads(), Long.valueOf(v.memberLoads().length)});
        }
        if (value instanceof Frame.FrameF32 v) {
            if (v.nodes().length % 2 != 0) throw new IllegalArgumentException("nodes must contain x,y pairs");
            return new Native.Struct("PzPzPzPzPz", new Object[] {v.nodes(), Long.valueOf(v.nodes().length / 2), v.members(), Long.valueOf(v.members().length), v.supports(), Long.valueOf(v.supports().length), v.loads(), Long.valueOf(v.loads().length), v.memberLoads(), Long.valueOf(v.memberLoads().length)});
        }
        throw new IllegalArgumentException("unknown model record: " + value.getClass());
    }
}
