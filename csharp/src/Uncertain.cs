#nullable enable
namespace RiceMath.Frame;

/// <summary>A measured number: a nominal value and a standard deviation in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. 0 is an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Returns an input without uncertainty (a standard deviation of 0).</summary>
    /// <param name="value">The exact value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Checks the standard deviation: it must be finite and not negative.</summary>
    /// <param name="name">The name of the input for the message, or an empty text.</param>
    /// <returns>This value.</returns>
    /// <exception cref="FrameException">Kind BadStdDev when the standard deviation is negative, infinite or NaN.</exception>
    public Measured Check(string name = "std_dev")
    {
        if (!(StdDev >= 0.0) || double.IsInfinity(StdDev))
        {
            throw new FrameException(ErrorKind.BadStdDev, name, "std_dev must be finite and not negative", null, null, null, null, StdDev);
        }

        return this;
    }
}

/// <summary>One output of a call with measured inputs: value, standard deviation, gradient and warnings.</summary>
public sealed class Uncertain
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string? reason;

    internal Uncertain(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        this.reason = reason;
    }

    /// <summary>Gets the warnings of this output, for example <c>near_limit: l</c>. Empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets a value that tells whether this output is available.</summary>
    public bool IsAvailable => reason is null;

    /// <summary>Gets the reason why this output is unavailable, or null.</summary>
    public string? UnavailableReason => reason;

    /// <summary>Gets the value. It has the bits of the plain result.</summary>
    /// <exception cref="FrameException">Kind Unavailable when the output is unavailable.</exception>
    public double Value => Require(value);

    /// <summary>Gets the standard deviation.</summary>
    /// <exception cref="FrameException">Kind Unavailable when the output is unavailable.</exception>
    public double StdDev => Require(stdDev);

    /// <summary>Gets a copy of the partial derivatives, one for each input, in the order of the plain call.</summary>
    /// <exception cref="FrameException">Kind Unavailable when the output is unavailable.</exception>
    public double[] Gradient
    {
        get
        {
            Require(0.0);
            return (double[])gradient.Clone();
        }
    }

    /// <inheritdoc />
    public override string ToString()
    {
        if (reason is not null)
        {
            return "unavailable: " + reason;
        }

        string text = FormattableString.Invariant($"{value:R} +/- {stdDev:R}");
        return Warnings.Count == 0 ? text : text + " (warning: " + string.Join("; ", Warnings) + ")";
    }

    private double Require(double x) => reason is null ? x : throw new FrameException(ErrorKind.Unavailable, string.Empty, reason, null, null, null, null, null);
}

internal static unsafe class UncertainCore
{
    internal static void CheckInputs(int values, int stdDevs, int corr, int n)
    {
        if (values != n)
        {
            throw new ArgumentException($"The length must be {n}, but it is {values}.", "value");
        }

        if (stdDevs != n)
        {
            throw new ArgumentException($"The length must be {n}, but it is {stdDevs}.", "stdDev");
        }

        if (corr != 0 && corr != n * n)
        {
            throw new ArgumentException($"The length must be {n * n} (or 0 for independent inputs), but it is {corr}.", "corr");
        }
    }

    internal static Uncertain[] Build(string[] names, double[] outValue, double[] outStdDev, int[] outNote, double[] outGrad)
    {
        int n = names.Length;
        var result = new Uncertain[outValue.Length];
        for (int o = 0; o < result.Length; o++)
        {
            int kind = outNote[o] & 255;
            int position = outNote[o] >> 8;
            string? input = position >= 1 && position <= n ? names[position - 1] : null;
            var warnings = new List<string>();
            string? reason = null;
            if (kind == 1)
            {
                warnings.Add("near_limit: " + input);
            }
            else if (kind == 2)
            {
                reason = NoteText(outNote[o]) + (input is null ? string.Empty : " (input " + input + ")");
            }

            result[o] = new Uncertain(outValue[o], outStdDev[o], outGrad[(o * n)..((o * n) + n)], warnings, reason);
        }

        return result;
    }

    private static string NoteText(int note) => System.Runtime.InteropServices.Marshal.PtrToStringUTF8((nint)Native.rm_frame_note_text(note)) ?? "unavailable";
}
