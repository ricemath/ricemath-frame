import Foundation
import XCTest

final class ReplayTests: XCTestCase {
    func testReplayOfTheReferenceRows() throws {
        guard let path = ProcessInfo.processInfo.environment["RICEMATH_SWIFT_REPLAY"] else {
            XCTFail("RICEMATH_SWIFT_REPLAY is not set")
            return
        }
        let replay = try Replay(path: path)
        XCTAssertFalse(replay.rows.isEmpty, "the replay file has no row")
        try replayAll(replay)
        XCTAssertGreaterThan(replay.compared.count, 0)
        let unreplayed = replay.rows.keys.filter { !replay.compared.contains($0) }.sorted()
        for name in unreplayed {
            print("no replay in Swift: \(name): the call is not in this package, see not-in-this-package.tsv")
        }
        let names = try headerNames().filter { $0.hasPrefix("rm_frame_") }
        let replayed = Set(replay.compared.map { "rm_frame_" + $0 })
        let others = names.filter { !replayed.contains($0) && !unreplayed.contains(String($0.dropFirst(9))) }
        for name in others.sorted() {
            print("no replay data: \(name): the reference program has no row for this call")
        }
    }
}
