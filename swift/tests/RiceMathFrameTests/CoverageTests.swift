import Foundation
import XCTest

func headerNames() throws -> [String] {
    let include = repositoryRoot().appendingPathComponent("capi/include")
    let pattern = try NSRegularExpression(
        pattern: #"^(?:int32_t |const char \*)(rm_frame_\w+)\("#, options: .anchorsMatchLines)
    var names: [String] = []
    for file in ["ricemath_frame.h", "ricemath_frame_uncertain.h"] {
        let text = try String(contentsOf: include.appendingPathComponent(file), encoding: .utf8)
        let range = NSRange(text.startIndex..., in: text)
        for match in pattern.matches(in: text, range: range) {
            if let part = Range(match.range(at: 1), in: text) { names.append(String(text[part])) }
        }
    }
    return names
}

func missingNames(names: [String], wrapper: String, skipped: Set<String>) -> [String] {
    names.filter { !wrapper.contains($0 + "(") && !skipped.contains($0) }
}

final class CoverageTests: XCTestCase {
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let root = repositoryRoot()
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "no function name was found in the C headers")
        let sources = root.appendingPathComponent("swift/Sources/RiceMathFrame")
        var wrapper = ""
        for file in try FileManager.default.contentsOfDirectory(atPath: sources.path).sorted()
        where file.hasSuffix(".swift") {
            wrapper += try String(contentsOf: sources.appendingPathComponent(file), encoding: .utf8)
        }
        let table = try String(
            contentsOf: root.appendingPathComponent("swift/not-in-this-package.tsv"), encoding: .utf8)
        var skipped = Set<String>()
        for line in table.split(separator: "\n") {
            let fields = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertEqual(fields.count, 2, "a line of not-in-this-package.tsv needs a tab and a reason")
            if fields.count == 2 {
                XCTAssertFalse(fields[1].isEmpty, "no reason for \(fields[0])")
                skipped.insert(String(fields[0]))
            }
        }
        for name in skipped {
            XCTAssertTrue(names.contains(name), "\(name) is in the skip list but not in the headers")
            XCTAssertFalse(wrapper.contains(name + "("), "\(name) has a call and a skip line")
        }
        let missing = missingNames(names: names, wrapper: wrapper, skipped: skipped)
        XCTAssertEqual(missing, [], "no Swift call and no reason for: \(missing.joined(separator: ", "))")
    }

    func testAMissingFunctionIsNamed() {
        let missing = missingNames(
            names: ["rm_frame_one", "rm_frame_two"], wrapper: "rm_frame_one(", skipped: [])
        XCTAssertEqual(missing, ["rm_frame_two"])
    }
}
