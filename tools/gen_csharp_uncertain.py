"""Write csharp/src/FrameUncertain.cs: the Measured overloads and the _propagate imports.

Run: python3 -I tools/gen_csharp_uncertain.py            (rewrite the file)
     python3 -I tools/gen_csharp_uncertain.py --check    (exit 1 when the file is out of date)
The function table is the one of tools/gen_capi_uncertain.py.
"""

import importlib.util
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TARGET = ROOT / "csharp/src/FrameUncertain.cs"


def load_table() -> list[tuple]:
    """Return the function table of the C header generator."""
    path = ROOT / "tools/gen_capi_uncertain.py"
    spec = importlib.util.spec_from_file_location("gen_capi_uncertain", path)
    if spec is None or spec.loader is None:
        message = f"cannot load {path}"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.FUNCTIONS


def camel(name: str) -> str:
    """Make a C# parameter name from a C name."""
    words = name.split("_")
    return words[0] + "".join(w[0].upper() + w[1:] for w in words[1:])


def pascal(name: str) -> str:
    """Make a C# method name from a C name."""
    return "".join(w[0].upper() + w[1:] for w in name.split("_"))


def native(entry: tuple) -> str:
    """Return the import of one _propagate function."""
    name, _module, _rust, _inputs, _outputs, release = entry
    rel = "int release, " if release else ""
    return (
        "    [LibraryImport(Lib)] internal static unsafe partial int "
        f"rm_frame_{name}_propagate(double* value, double* stdDev, double* corr, {rel}"
        "double* outValue, double* outStdDev, int* outNote, double* outGrad, ErrorDetail* detail);"
    )


def method(entry: tuple) -> str:
    """Return the C# source of the two overloads of one function."""
    name, _module, _rust, inputs, outputs, release = entry
    names = inputs.split()
    cs = pascal(name)
    words = " ".join(name.split("_"))
    params = [camel(n) for n in names]
    n = len(names)
    sig = ", ".join(f"Measured {p}" for p in params)
    extra_sig = ", Release release" if release else ""
    extra_arg = ", release" if release else ""
    values = ", ".join(f"{p}.Value" for p in params)
    devs = ", ".join(f"{p}.StdDev" for p in params)
    literal = ", ".join(f'"{x}"' for x in names)
    rel_native = "(int)release, " if release else ""
    rel_doc = [
        '    /// <param name="release">The release code, exact, as in the plain call.</param>'
    ]
    lines = [
        f"    /// <summary>Calculates {words} with measured inputs (plain call above).</summary>"
    ]
    lines += [
        f'    /// <param name="{p}">The measured input {x}.</param>'
        for p, x in zip(params, names, strict=True)
    ]
    lines += rel_doc if release else []
    lines += [
        f"    /// <returns>{outputs} output(s), in the order of the plain call.</returns>",
        f"    public static Uncertain[] {cs}({sig}{extra_sig})",
        "    {",
        f"        return {cs}Propagate(new[] {{ {values} }},",
        f"            new[] {{ {devs} }}, default{extra_arg});",
        "    }",
        "",
        f"    /// <summary>Calculates {words} from spans and a correlation matrix.</summary>",
        '    /// <param name="value">The nominal values, in the order of the plain call.</param>',
        '    /// <param name="stdDev">The standard deviations. 0 is an exact input.</param>',
        '    /// <param name="corr">The correlation matrix (row-major), or empty.</param>',
    ]
    lines += rel_doc if release else []
    lines += [
        f"    /// <returns>{outputs} output(s), each with its gradient.</returns>",
        f"    public static Uncertain[] {cs}Propagate(ReadOnlySpan<double> value,",
        f"        ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr{extra_sig})",
        "    {",
        f"        UncertainCore.CheckInputs(value.Length, stdDev.Length, corr.Length, {n});",
        f"        var outValue = new double[{outputs}];",
        f"        var outStdDev = new double[{outputs}];",
        f"        var outNote = new int[{outputs}];",
        f"        var outGrad = new double[{outputs * n}];",
        "        ErrorDetail detail;",
        "        fixed (double* pValue = value, pStdDev = stdDev, pCorr = corr,",
        "            pOutValue = outValue, pOutStdDev = outStdDev, pOutGrad = outGrad)",
        "        fixed (int* pOutNote = outNote)",
        "        {",
        f"            int status = Native.rm_frame_{name}_propagate(pValue, pStdDev, pCorr,",
        f"                {rel_native}pOutValue, pOutStdDev, pOutNote, pOutGrad, &detail);",
        "            Check(status, detail);",
        "        }",
        "",
        f"        return UncertainCore.Build(new[] {{ {literal} }}, outValue, outStdDev,",
        "            outNote, outGrad);",
        "    }",
    ]
    return "\n".join(lines) + "\n"


def source() -> str:
    """Return the whole generated file."""
    table = load_table()
    head = (
        "// <auto-generated>From tools/gen_csharp_uncertain.py.</auto-generated>\n"
        "#nullable enable\n"
        "using System.Runtime.InteropServices;\n\n"
        "namespace RiceMath.Frame;\n\n"
        "internal static unsafe partial class Native\n{\n"
        "    [LibraryImport(Lib)] internal static partial byte* rm_frame_note_text(int note);\n"
    )
    head += "\n".join(native(e) for e in table)
    head += "\n}\n\npublic static unsafe partial class FrameApi\n{\n"
    return head + "\n".join(method(e) for e in table) + "}\n"


def main() -> int:
    """Rewrite the file, or check it."""
    new = source()
    if "--check" in sys.argv:
        return 0 if TARGET.exists() and TARGET.read_text() == new else 1
    TARGET.write_text(new)
    return 0


if __name__ == "__main__":
    sys.exit(main())
