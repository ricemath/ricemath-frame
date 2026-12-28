import RiceMathFrame
import XCTest

final class BehaviourTests: XCTestCase {
    func testErrorKindAndField() {
        XCTAssertThrowsError(try fefUniform(w: 1.0, l: -1.0)) { error in
            guard let failure = error as? FrameError else { return XCTFail("wrong error type") }
            XCTAssertEqual(failure.kind, .invalidInput)
            XCTAssertEqual(failure.field, "l")
            XCTAssertEqual(failure.argument, 1)
            XCTAssertFalse(failure.reason.isEmpty)
        }
    }

    func testFloatErrorAndBadArrayLength() {
        XCTAssertThrowsError(try fefUniform(w: Float(1), l: Float(-1))) { error in
            XCTAssertEqual((error as? FrameError)?.kind, .invalidInput)
        }
        XCTAssertThrowsError(
            try trussGlobalStiffness(e: 200.0, a: 1.0, start: [0.0], end: [4.0, 0.0])
        ) { error in
            XCTAssertEqual((error as? FrameError)?.field, "start")
        }
    }

    func testBadStandardDeviation() {
        let bad = Uncertain(value: 1.0, stdDev: -1.0)
        XCTAssertThrowsError(try fefUniformUncertain(w: bad, l: Uncertain(value: 3.0))) { error in
            let failure = error as? FrameError
            XCTAssertEqual(failure?.kind, .badStdDev)
            XCTAssertEqual(failure?.argument, 0)
        }
    }

    func testUncertainValueEqualsPlainValue() throws {
        let plain = try fefUniform(w: -2.0, l: 3.0)
        let measured = try fefUniformUncertain(
            w: Uncertain(value: -2.0, stdDev: 0.1), l: Uncertain(value: 3.0))
        XCTAssertEqual(measured.map { $0.value }, plain)
        XCTAssertEqual(measured[1].note.kind, .none)
        XCTAssertGreaterThan(measured[1].stdDev, 0)
        let exact = try fefUniformUncertain(w: Uncertain(value: -2.0), l: Uncertain(value: 3.0))
        XCTAssertEqual(exact.map { $0.stdDev }, [Double](repeating: 0, count: 6))
    }

    func testVersionAndKindNames() {
        XCTAssertFalse(version().isEmpty)
        XCTAssertEqual(errorKind(code: 1), .invalidInput)
        XCTAssertEqual(errorKind(code: 1 + 256), .invalidInput)
        XCTAssertFalse(errorKindName(code: 3).isEmpty)
    }

    func testFourThreads() async throws {
        let expected = try frameLocalStiffness(e: 200.0, a: 1.0, i: 3.0, l: 4.0)
        let results = try await withThrowingTaskGroup(of: [[Double]].self) { group in
            for _ in 0..<4 {
                group.addTask {
                    try (0..<200).map { _ in try frameLocalStiffness(e: 200.0, a: 1.0, i: 3.0, l: 4.0) }
                }
            }
            var all: [[Double]] = []
            for try await part in group { all += part }
            return all
        }
        XCTAssertEqual(results.count, 800)
        XCTAssertTrue(results.allSatisfy { $0 == expected })
    }
}
