import Foundation
import XCTest

enum ReplayError: Error {
    case missingRow(String)
    case missingData(String)
    case badNumber(String)
}

/// The rows of the C reference program: one line per call, name then the numbers of the outputs.
final class Replay {
    var rows: [String: [String]] = [:]
    var compared: Set<String> = []

    init(path: String) throws {
        let text = try String(contentsOfFile: path, encoding: .utf8)
        for line in text.split(separator: "\n") {
            let fields = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            rows[fields[0]] = Array(fields.dropFirst())
        }
    }

    /// Compare each output with the C row, bit for bit, as the Java test does.
    func compare(_ name: String, _ arrays: [[Double]]) throws {
        guard let want = rows[name] else { throw ReplayError.missingRow(name) }
        let got = arrays.flatMap { $0 }
        XCTAssertEqual(got.count, want.count, "output count of \(name)")
        for (index, pair) in zip(got, want).enumerated() {
            guard let expected = Double(pair.1) else { throw ReplayError.badNumber(pair.1) }
            XCTAssertEqual(
                pair.0.bitPattern, expected.bitPattern,
                "\(name)[\(index)] got \(pair.0) expected \(expected)")
        }
        compared.insert(name)
    }
}

func repositoryRoot() -> URL {
    var url = URL(fileURLWithPath: #filePath)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}
