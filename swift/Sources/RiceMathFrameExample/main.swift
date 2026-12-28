import RiceMathFrame

do {
    let forces = try fefUniform(w: -2.0, l: 3.0)
    print(forces)
    let measured = try fefUniformUncertain(
        w: Uncertain(value: -2.0, stdDev: 0.1), l: Uncertain(value: 3.0))
    print(measured[1].value, measured[1].stdDev, measured[1].note.kind)
    _ = try fefUniform(w: 1.0, l: -1.0)
} catch let error as FrameError {
    print("\(error.kind): \(error.field)")
}
