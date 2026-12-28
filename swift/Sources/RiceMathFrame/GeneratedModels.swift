// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.
// The model types of the trusses and the frames.

import CRiceMathFrame

/// A bar of a truss.
public struct Bar: Sendable {
    public var start: Int
    public var end: Int
    public var e: Double
    public var area: Double

    /// Make a bar between two nodes.
    public init(start: Int, end: Int, e: Double, area: Double) {
        self.start = start
        self.end = end
        self.e = e
        self.area = area
    }
}

/// A member of a frame. `release` is 0 neither, 1 start, 2 end, 3 both.
public struct Member: Sendable {
    public var start: Int
    public var end: Int
    public var e: Double
    public var area: Double
    public var inertia: Double
    public var release: Int32

    /// Make a member between two nodes.
    public init(start: Int, end: Int, e: Double, area: Double, inertia: Double, release: Int32 = 0) {
        self.start = start
        self.end = end
        self.e = e
        self.area = area
        self.inertia = inertia
        self.release = release
    }
}

/// A support: three fix flags (1 fixed) and three spring stiffnesses.
public struct Support: Sendable {
    public var node: Int
    public var fix: [Int32]
    public var spring: [Double]

    /// Make a support of one node.
    public init(node: Int, fix: [Int32], spring: [Double] = [0, 0, 0]) {
        self.node = node
        self.fix = fix
        self.spring = spring
    }
}

/// A load on a node: two forces and a moment.
public struct NodalLoad: Sendable {
    public var node: Int
    public var force: [Double]

    /// Make a load of one node.
    public init(node: Int, force: [Double]) {
        self.node = node
        self.force = force
    }
}

/// The end forces of a load on a member.
public struct MemberLoad: Sendable {
    public var member: Int
    public var fef: [Double]

    /// Make the load of one member.
    public init(member: Int, fef: [Double]) {
        self.member = member
        self.fef = fef
    }
}

/// A truss. `nodes` is the flat list `[x, y, x, y, ...]`.
public struct Truss: Sendable {
    public var nodes: [Double]
    public var bars: [Bar]
    public var supports: [Support]
    public var loads: [NodalLoad]

    /// Make a truss.
    public init(nodes: [Double], bars: [Bar], supports: [Support], loads: [NodalLoad]) {
        self.nodes = nodes
        self.bars = bars
        self.supports = supports
        self.loads = loads
    }

    func withRaw(_ body: (UnsafePointer<rm_frame_truss>) -> Int32) throws -> Int32 {
        try require(nodes, multipleOf: 2, name: "nodes")
        let rawBars = bars.map {
            rm_frame_bar(start: $0.start, end: $0.end, e: $0.e, area: $0.area)
        }
        let rawSupports = try supports.map { try $0.raw() }
        let rawLoads = try loads.map { try $0.raw() }
        return nodes.withUnsafeBufferPointer { points in
            rawBars.withUnsafeBufferPointer { barPointer in
                rawSupports.withUnsafeBufferPointer { supportPointer in
                    rawLoads.withUnsafeBufferPointer { loadPointer in
                        let pairs = UnsafeRawPointer(points.baseAddress)?
                            .assumingMemoryBound(to: (Double, Double).self)
                        let model = rm_frame_truss(
                            nodes: pairs, n_nodes: points.count / 2,
                            bars: barPointer.baseAddress, n_bars: barPointer.count,
                            supports: supportPointer.baseAddress, n_supports: supportPointer.count,
                            loads: loadPointer.baseAddress, n_loads: loadPointer.count)
                        return withUnsafePointer(to: model) { body($0) }
                    }
                }
            }
        }
    }
}

/// A frame. `nodes` is the flat list `[x, y, x, y, ...]`.
public struct FrameModel: Sendable {
    public var nodes: [Double]
    public var members: [Member]
    public var supports: [Support]
    public var loads: [NodalLoad]
    public var memberLoads: [MemberLoad]

    /// Make a frame.
    public init(
        nodes: [Double], members: [Member], supports: [Support], loads: [NodalLoad],
        memberLoads: [MemberLoad] = []
    ) {
        self.nodes = nodes
        self.members = members
        self.supports = supports
        self.loads = loads
        self.memberLoads = memberLoads
    }

    func withRaw(_ body: (UnsafePointer<rm_frame_frame>) -> Int32) throws -> Int32 {
        try require(nodes, multipleOf: 2, name: "nodes")
        let rawMembers = members.map {
            rm_frame_member(
                start: $0.start, end: $0.end, e: $0.e, area: $0.area, inertia: $0.inertia,
                release: $0.release)
        }
        let rawSupports = try supports.map { try $0.raw() }
        let rawLoads = try loads.map { try $0.raw() }
        let rawMemberLoads = try memberLoads.map { try $0.raw() }
        return nodes.withUnsafeBufferPointer { points in
            rawMembers.withUnsafeBufferPointer { memberPointer in
                rawSupports.withUnsafeBufferPointer { supportPointer in
                    rawLoads.withUnsafeBufferPointer { loadPointer in
                        rawMemberLoads.withUnsafeBufferPointer { memberLoadPointer in
                            let pairs = UnsafeRawPointer(points.baseAddress)?
                                .assumingMemoryBound(to: (Double, Double).self)
                            let model = rm_frame_frame(
                                nodes: pairs, n_nodes: points.count / 2,
                                members: memberPointer.baseAddress, n_members: memberPointer.count,
                                supports: supportPointer.baseAddress,
                                n_supports: supportPointer.count,
                                loads: loadPointer.baseAddress, n_loads: loadPointer.count,
                                member_loads: memberLoadPointer.baseAddress,
                                n_member_loads: memberLoadPointer.count)
                            return withUnsafePointer(to: model) { body($0) }
                        }
                    }
                }
            }
        }
    }
}

extension Support {
    func raw() throws -> rm_frame_support {
        try require(fix, count: 3, name: "fix")
        try require(spring, count: 3, name: "spring")
        return rm_frame_support(
            node: node, fix: (fix[0], fix[1], fix[2]), spring: (spring[0], spring[1], spring[2]))
    }
}

extension NodalLoad {
    func raw() throws -> rm_frame_nodal_load {
        try require(force, count: 3, name: "force")
        return rm_frame_nodal_load(node: node, force: (force[0], force[1], force[2]))
    }
}

extension MemberLoad {
    func raw() throws -> rm_frame_member_load {
        try require(fef, count: 6, name: "fef")
        return rm_frame_member_load(
            member: member, fef: (fef[0], fef[1], fef[2], fef[3], fef[4], fef[5]))
    }
}

/// A bar of a truss.
public struct BarF32: Sendable {
    public var start: Int
    public var end: Int
    public var e: Float
    public var area: Float

    /// Make a bar between two nodes.
    public init(start: Int, end: Int, e: Float, area: Float) {
        self.start = start
        self.end = end
        self.e = e
        self.area = area
    }
}

/// A member of a frame. `release` is 0 neither, 1 start, 2 end, 3 both.
public struct MemberF32: Sendable {
    public var start: Int
    public var end: Int
    public var e: Float
    public var area: Float
    public var inertia: Float
    public var release: Int32

    /// Make a member between two nodes.
    public init(start: Int, end: Int, e: Float, area: Float, inertia: Float, release: Int32 = 0) {
        self.start = start
        self.end = end
        self.e = e
        self.area = area
        self.inertia = inertia
        self.release = release
    }
}

/// A support: three fix flags (1 fixed) and three spring stiffnesses.
public struct SupportF32: Sendable {
    public var node: Int
    public var fix: [Int32]
    public var spring: [Float]

    /// Make a support of one node.
    public init(node: Int, fix: [Int32], spring: [Float] = [0, 0, 0]) {
        self.node = node
        self.fix = fix
        self.spring = spring
    }
}

/// A load on a node: two forces and a moment.
public struct NodalLoadF32: Sendable {
    public var node: Int
    public var force: [Float]

    /// Make a load of one node.
    public init(node: Int, force: [Float]) {
        self.node = node
        self.force = force
    }
}

/// The end forces of a load on a member.
public struct MemberLoadF32: Sendable {
    public var member: Int
    public var fef: [Float]

    /// Make the load of one member.
    public init(member: Int, fef: [Float]) {
        self.member = member
        self.fef = fef
    }
}

/// A truss. `nodes` is the flat list `[x, y, x, y, ...]`.
public struct TrussF32: Sendable {
    public var nodes: [Float]
    public var bars: [BarF32]
    public var supports: [SupportF32]
    public var loads: [NodalLoadF32]

    /// Make a truss.
    public init(nodes: [Float], bars: [BarF32], supports: [SupportF32], loads: [NodalLoadF32]) {
        self.nodes = nodes
        self.bars = bars
        self.supports = supports
        self.loads = loads
    }

    func withRaw(_ body: (UnsafePointer<rm_frame_truss_f32>) -> Int32) throws -> Int32 {
        try require(nodes, multipleOf: 2, name: "nodes")
        let rawBars = bars.map {
            rm_frame_bar_f32(start: $0.start, end: $0.end, e: $0.e, area: $0.area)
        }
        let rawSupports = try supports.map { try $0.raw() }
        let rawLoads = try loads.map { try $0.raw() }
        return nodes.withUnsafeBufferPointer { points in
            rawBars.withUnsafeBufferPointer { barPointer in
                rawSupports.withUnsafeBufferPointer { supportPointer in
                    rawLoads.withUnsafeBufferPointer { loadPointer in
                        let pairs = UnsafeRawPointer(points.baseAddress)?
                            .assumingMemoryBound(to: (Float, Float).self)
                        let model = rm_frame_truss_f32(
                            nodes: pairs, n_nodes: points.count / 2,
                            bars: barPointer.baseAddress, n_bars: barPointer.count,
                            supports: supportPointer.baseAddress, n_supports: supportPointer.count,
                            loads: loadPointer.baseAddress, n_loads: loadPointer.count)
                        return withUnsafePointer(to: model) { body($0) }
                    }
                }
            }
        }
    }
}

/// A frame. `nodes` is the flat list `[x, y, x, y, ...]`.
public struct FrameModelF32: Sendable {
    public var nodes: [Float]
    public var members: [MemberF32]
    public var supports: [SupportF32]
    public var loads: [NodalLoadF32]
    public var memberLoads: [MemberLoadF32]

    /// Make a frame.
    public init(
        nodes: [Float], members: [MemberF32], supports: [SupportF32], loads: [NodalLoadF32],
        memberLoads: [MemberLoadF32] = []
    ) {
        self.nodes = nodes
        self.members = members
        self.supports = supports
        self.loads = loads
        self.memberLoads = memberLoads
    }

    func withRaw(_ body: (UnsafePointer<rm_frame_frame_f32>) -> Int32) throws -> Int32 {
        try require(nodes, multipleOf: 2, name: "nodes")
        let rawMembers = members.map {
            rm_frame_member_f32(
                start: $0.start, end: $0.end, e: $0.e, area: $0.area, inertia: $0.inertia,
                release: $0.release)
        }
        let rawSupports = try supports.map { try $0.raw() }
        let rawLoads = try loads.map { try $0.raw() }
        let rawMemberLoads = try memberLoads.map { try $0.raw() }
        return nodes.withUnsafeBufferPointer { points in
            rawMembers.withUnsafeBufferPointer { memberPointer in
                rawSupports.withUnsafeBufferPointer { supportPointer in
                    rawLoads.withUnsafeBufferPointer { loadPointer in
                        rawMemberLoads.withUnsafeBufferPointer { memberLoadPointer in
                            let pairs = UnsafeRawPointer(points.baseAddress)?
                                .assumingMemoryBound(to: (Float, Float).self)
                            let model = rm_frame_frame_f32(
                                nodes: pairs, n_nodes: points.count / 2,
                                members: memberPointer.baseAddress, n_members: memberPointer.count,
                                supports: supportPointer.baseAddress,
                                n_supports: supportPointer.count,
                                loads: loadPointer.baseAddress, n_loads: loadPointer.count,
                                member_loads: memberLoadPointer.baseAddress,
                                n_member_loads: memberLoadPointer.count)
                            return withUnsafePointer(to: model) { body($0) }
                        }
                    }
                }
            }
        }
    }
}

extension SupportF32 {
    func raw() throws -> rm_frame_support_f32 {
        try require(fix, count: 3, name: "fix")
        try require(spring, count: 3, name: "spring")
        return rm_frame_support_f32(
            node: node, fix: (fix[0], fix[1], fix[2]), spring: (spring[0], spring[1], spring[2]))
    }
}

extension NodalLoadF32 {
    func raw() throws -> rm_frame_nodal_load_f32 {
        try require(force, count: 3, name: "force")
        return rm_frame_nodal_load_f32(node: node, force: (force[0], force[1], force[2]))
    }
}

extension MemberLoadF32 {
    func raw() throws -> rm_frame_member_load_f32 {
        try require(fef, count: 6, name: "fef")
        return rm_frame_member_load_f32(
            member: member, fef: (fef[0], fef[1], fef[2], fef[3], fef[4], fef[5]))
    }
}
