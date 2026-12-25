using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Frame;

/// <summary>The kind of an error of the library.</summary>
public enum ErrorKind
{
    /// <summary>An input is invalid.</summary>
    InvalidInput = 1,

    /// <summary>The model is unstable.</summary>
    Unstable = 2,

    /// <summary>No finite result exists.</summary>
    NoValue = 3,

    /// <summary>A required pointer is null.</summary>
    NullPointer = 4,

    /// <summary>The core call panicked.</summary>
    Panic = 5,

    /// <summary>An unrecognized core error.</summary>
    UnknownError = 6,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 7,

    /// <summary>The correlation matrix is not valid.</summary>
    BadCorrelation = 8,

    /// <summary>The only output has no correct standard deviation.</summary>
    Unavailable = 9,
}

/// <summary>The error detail that the C library writes with an error.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

/// <summary>The one exception of the library. It names the error kind and the detail fields.</summary>
public sealed class FrameException : Exception
{
    internal FrameException(ErrorKind kind, string field, string reason, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base(Describe(kind, field, reason))
    {
        Kind = kind;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the name of the input that caused the error, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets the reason in plain words.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected integer, when the library gives one.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the found integer, when the library gives one.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the faulty item, when the library gives one.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected floating value, when the library gives one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the found floating value, when the library gives one.</summary>
    public double? FoundValue { get; }

    internal static unsafe FrameException From(int status, in ErrorDetail detail)
    {
        int raw = Native.rm_frame_error_kind(status);
        var kind = raw >= 1 && raw <= 9 ? (ErrorKind)raw : ErrorKind.UnknownError;
        uint set = detail.Set;
        fixed (ErrorDetail* d = &detail)
        {
            string field = Text(d->Field, 32);
            string reason = Text(d->Reason, 128);
            return new FrameException(
                kind,
                field,
                reason,
                (set & 1) != 0 ? d->Expected : null,
                (set & 2) != 0 ? d->Found : null,
                (set & 4) != 0 ? d->Index : null,
                (set & 8) != 0 ? d->ExpectedValue : null,
                (set & 16) != 0 ? d->FoundValue : null);
        }
    }

    private static unsafe string Text(byte* bytes, int max)
    {
        int n = 0;
        while (n < max && bytes[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(bytes, n);
    }

    private static string Describe(ErrorKind kind, string field, string reason)
    {
        string where = field.Length > 0 ? $" ({field})" : string.Empty;
        return reason.Length > 0 ? $"{kind}{where}: {reason}" : $"{kind}{where}";
    }
}
