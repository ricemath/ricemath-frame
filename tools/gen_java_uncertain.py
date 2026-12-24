"""Write the Measured overloads of java/.../Frame.java between the generated markers.

Run: python3 -I tools/gen_java_uncertain.py            (rewrite the block)
     python3 -I tools/gen_java_uncertain.py --check    (exit 1 when the block is out of date)
The function table is the one of tools/gen_capi_uncertain.py.
"""

import importlib.util
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FRAME = ROOT / "java/src/main/java/com/ricemath/frame/Frame.java"
BEGIN = "    // BEGIN GENERATED UNCERTAIN (python3 -I tools/gen_java_uncertain.py)\n"
END = "    // END GENERATED UNCERTAIN\n"
FAIL = "     * @throws FrameException if the C library rejects the input"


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
    """Make a Java name from a C name."""
    words = name.split("_")
    return words[0] + "".join(w[0].upper() + w[1:] for w in words[1:])


def returns(outputs: int) -> str:
    """Return the javadoc line for the result."""
    plural = "s" if outputs != 1 else ""
    return f"     * @return {outputs} output{plural}, in the order of the plain call"


def method(entry: tuple) -> str:
    """Return the Java source of the two overloads of one function."""
    name, _module, _rust, inputs, outputs, release = entry
    names = inputs.split()
    java = camel(name)
    words = " ".join(name.split("_"))
    params = [camel(n) for n in names]
    signature = ", ".join(f"Measured {p}" for p in params)
    array = "new Measured[] {" + ", ".join(params) + "}"
    literal = "new String[] {" + ", ".join(f'"{n}"' for n in names) + "}"
    extra = ", int release" if release else ""
    arg = "release" if release else "-1"
    rel_doc = ["     * @param release release code, exact, as in the plain call"] if release else []
    first = [f"    /** {words} with measured inputs (the plain call is above)."]
    first += [
        f"     * @param {p} measured input {n}, one measured number (value, std_dev)"
        for p, n in zip(params, names, strict=True)
    ]
    first += [*rel_doc, returns(outputs), FAIL, "     */"]
    first += [
        f"    public static Uncertain[] {java}({signature}{extra}) {{",
        f'        return Uncertainty.run("{name}", {literal}, {outputs},',
        f"            {array}, {arg});",
        "    }",
    ]
    second = [
        f"    /** {words} with arrays and a correlation matrix.",
        "     * @param value nominal values, in the order of the plain call",
        "     * @param stdDev standard deviations, same length; 0 is an exact input",
        "     * @param corr correlation matrix, row-major; null is independent",
        *rel_doc,
        returns(outputs).replace("in the order of the plain call", "each with its gradient"),
        FAIL,
        "     */",
        f"    public static Uncertain[] {java}Propagate(double[] value, double[] stdDev,",
        f"                                              double[] corr{extra}) {{",
        f'        return Uncertainty.propagate("{name}", {literal}, {outputs},',
        f"            value, stdDev, corr, {arg});",
        "    }",
    ]
    return "\n".join(first + second) + "\n"


def block() -> str:
    """Return the whole generated block."""
    return BEGIN + "".join(method(e) for e in load_table()) + END


def main() -> int:
    """Rewrite the block, or check it."""
    text = FRAME.read_text()
    start = text.find(BEGIN)
    if start < 0:
        stop = text.rstrip().rfind("}")
        new = text[:stop] + block() + text[stop:]
    else:
        stop = text.index(END) + len(END)
        new = text[:start] + block() + text[stop:]
    if "--check" in sys.argv:
        return 0 if new == text else 1
    FRAME.write_text(new)
    return 0


if __name__ == "__main__":
    sys.exit(main())
