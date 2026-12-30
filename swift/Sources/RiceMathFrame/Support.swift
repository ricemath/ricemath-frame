import CRiceMathFrame

/// The kind of an error of the C library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case unstable = 2
    case noValue = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case badStdDev = 7
    case badCorrelation = 8
    case unavailable = 9
    case other = 0
}

/// An error that a call of the library reports.
public struct FrameError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status code of the C call.
    public let code: Int32
    /// The zero-based position of the argument, or nil.
    public let argument: Int?
    /// The name of the field that is not valid, or an empty text.
    public let field: String
    /// The reason that the library gives, or an empty text.
    public let reason: String

    /// Make an error from its parts.
    public init(kind: ErrorKind, code: Int32, argument: Int?, field: String, reason: String) {
        self.kind = kind
        self.code = code
        self.argument = argument
        self.field = field
        self.reason = reason
    }

    /// The error as one line of text.
    public var description: String {
        "\(kind): \(field) \(reason)"
    }
}

/// A number with its standard deviation, as an input.
public struct Uncertain<Value: BinaryFloatingPoint & Sendable>: Sendable {
    /// The nominal value.
    public var value: Value
    /// The standard deviation; 0 means an exact value.
    public var stdDev: Value

    /// Make an input value.
    public init(value: Value, stdDev: Value = 0) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// The kind of a note on a result with a standard deviation.
public enum NoteKind: Sendable {
    case none
    case nearLimit
    case unavailable
}

/// The note of a result with a standard deviation.
public struct Note: Sendable, Equatable {
    /// The kind of the note.
    public let kind: NoteKind
    /// The zero-based position of the input that the note names, or nil.
    public let input: Int?
    /// The text of the library for the note.
    public let text: String

    /// Make a note from the code of the C library.
    public init(code: Int32) {
        switch code & 255 {
        case 1: kind = .nearLimit
        case 2: kind = .unavailable
        default: kind = .none
        }
        input = code > 255 ? Int(code >> 8) - 1 : nil
        text = rm_frame_note_text(code).map { String(cString: $0) } ?? ""
    }
}

/// A result with its standard deviation and its note.
public struct Measured<Value: BinaryFloatingPoint & Sendable>: Sendable {
    /// The value, the same as the result of the plain call.
    public let value: Value
    /// The standard deviation; NaN when the note says unavailable.
    public let stdDev: Value
    /// The note: read it after every call.
    public let note: Note

    /// Make a result.
    public init(value: Value, stdDev: Value, note: Note) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
}

/// The text of the version of the C library.
public func version() -> String {
    String(cString: rm_frame_version())
}

/// The kind of a status code.
public func errorKind(code: Int32) -> ErrorKind {
    ErrorKind(rawValue: rm_frame_error_kind(code)) ?? .other
}

/// The name of the kind of a status code.
public func errorKindName(code: Int32) -> String {
    String(cString: rm_frame_error_kind_name(code))
}

func text<Tuple>(_ tuple: inout Tuple) -> String {
    withUnsafeBytes(of: &tuple) { bytes in
        let end = bytes.firstIndex(of: 0) ?? bytes.endIndex
        return String(decoding: bytes[bytes.startIndex..<end], as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: inout rm_frame_error_detail) throws {
    if code == 0 { return }
    throw FrameError(
        kind: errorKind(code: code),
        code: code,
        argument: code > 255 ? Int(code >> 8) - 1 : nil,
        field: text(&detail.field),
        reason: text(&detail.reason))
}

func require<Value>(_ array: [Value], count: Int, name: String) throws {
    if array.count == count { return }
    throw FrameError(
        kind: .invalidInput, code: 1, argument: nil, field: name,
        reason: "expected \(count) values, found \(array.count)")
}

func require<Value>(_ array: [Value], multipleOf factor: Int, name: String) throws {
    if array.count % factor == 0 { return }
    throw FrameError(
        kind: .invalidInput, code: 1, argument: nil, field: name,
        reason: "the count must be a multiple of \(factor), found \(array.count)")
}
