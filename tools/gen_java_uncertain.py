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


def load_table():
    path = ROOT / "tools/gen_capi_uncertain.py"
    spec = importlib.util.spec_from_file_location("gen_capi_uncertain", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.FUNCTIONS


def camel(name):
    words = name.split("_")
    return words[0] + "".join(w[0].upper() + w[1:] for w in words[1:])


def method(entry):
    name, _module, _rust, inputs, outputs, release = entry
    names = inputs.split()
    java = camel(name)
    words = " ".join(name.split("_"))
    params = [camel(n) for n in names]
    plain_args = ", ".join(f"Measured {p}" for p in params)
    array = "new Measured[] {" + ", ".join(params) + "}"
    names_literal = ", ".join(f'"{n}"' for n in names)
    release_param = ", int release" if release else ""
    release_arg = "release" if release else "-1"
    lines = [f"    /** {words} with measured inputs (the plain call is above)."]
    lines += [f"     * @param {p} measured input {n}, one measured number (value, std_dev)"
              for p, n in zip(params, names)]
    if release:
        lines.append("     * @param release release code, exact, as in the plain call")
    lines.append(f"     * @return {outputs} output{'s' if outputs != 1 else ''}, in the order of the plain call")
    lines.append("     * @throws FrameException if the C library rejects the input")
    lines.append("     */")
    lines.append(f"    public static Uncertain[] {java}({plain_args}{release_param}) {{")
    lines.append(f'        return Uncertainty.run("{name}", new String[] {{{names_literal}}}, {outputs},')
    lines.append(f"            {array}, {release_arg});")
    lines.append("    }")
    lines.append(f"    /** {words} with arrays and a correlation matrix.")
    lines.append("     * @param value nominal values, in the order of the plain call")
    lines.append("     * @param stdDev standard deviations, same length; 0 is an exact input")
    lines.append("     * @param corr correlation matrix, row-major, one row for each input; null is independent")
    if release:
        lines.append("     * @param release release code, exact, as in the plain call")
    lines.append(f"     * @return {outputs} output{'s' if outputs != 1 else ''}, each with its full gradient")
    lines.append("     * @throws FrameException if the C library rejects the input")
    lines.append("     */")
    lines.append(f"    public static Uncertain[] {java}Propagate(double[] value, double[] stdDev, double[] corr{release_param}) {{")
    lines.append(f'        return Uncertainty.propagate("{name}", new String[] {{{names_literal}}}, {outputs},')
    lines.append(f"            value, stdDev, corr, {release_arg});")
    lines.append("    }")
    return "\n".join(lines) + "\n"


def block():
    return BEGIN + "".join(method(e) for e in load_table()) + END


def main():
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
