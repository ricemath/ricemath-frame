"""Coverage and boundary tests for number dispatch."""

# Tests decode the generator's exact catalogue examples, never fixture values.
import csv
import ctypes
import inspect
import struct
import sys
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING, cast

import pyrmathframe as frame
import pytest
from pyrmathframe import _errors, _functions, _numbers
from pyrmathframe._number_data import SPECS

if TYPE_CHECKING:
    from pyrmathframe import _TrussModel


def test_exact_dispatch() -> None:
    """Given exact inputs, when amplified, then the result remains a fraction."""
    assert frame.frame3d_amplify_p_delta_af(Fraction(1, 3), 1, 4) == Fraction(4, 9)
    assert isinstance(frame.frame3d_amplify_p_delta_af(1, 1, 4), Fraction)


def test_large_rounded_integer() -> None:
    """Given an unrepresentable integer, when rounded, then conversion fails."""
    with pytest.raises((ValueError, OverflowError)):
        frame.fef_uniform(2**53 + 1, 2)


ROOT = Path(__file__).resolve().parents[2]
CASES = [
    (name, form) for name, spec in SPECS.items() for form, entry in spec["forms"].items() if entry
]


def _arguments(name: str, form: str) -> list:
    spec = SPECS[name]
    result = []
    for (_, kind, count, _), encoded in zip(spec["params"], spec["example"], strict=True):
        if kind != "double":
            result.append(encoded)
            continue

        def convert(pair: list) -> object:
            value = Fraction(*pair)
            if form == "integer":
                return int(value)
            if form == "f32":
                return ctypes.c_float(float(value)).value
            return value if form == "ratio" else float(value)

        result.append([convert(v) for v in encoded] if count else convert(encoded))
    return result


def _flat(value: object) -> list:
    if isinstance(value, tuple):
        return [v for item in value for v in _flat(item)]
    return [value]


@pytest.mark.parametrize(("name", "form"), CASES)
def test_catalogue_example(name: str, form: str) -> None:
    """Given each catalogue example, when dispatched, then the native result agrees."""
    args = _arguments(name, form)
    plain_args = [
        vars(_numbers)["_map"](value, float) if p[1] == "double" else value
        for p, value in zip(SPECS[name]["params"], args, strict=True)
    ]
    function = getattr(frame, name + ("_f32" if form == "f32" else ""))
    # Integer examples can truncate a positive section dimension to zero.
    # Such cases must preserve the same argument error as the plain binding.
    expected_args = _arguments(name, "plain") if form == "f32" else plain_args
    try:
        expected = _functions.public()[name](*expected_args)
    except _errors.FrameError as error:
        status = error.status
        with pytest.raises(getattr(frame, type(error).__name__)) as caught:
            function(*args)
    else:
        actual = function(*args)
        if SPECS[name]["exact"] and form != "f32":
            first, p, critical = map(Fraction, args)
            assert actual == first / (1 - p / critical)
            assert isinstance(actual, Fraction)
        else:
            assert _flat(actual) == pytest.approx(_flat(expected), rel=2e-5, abs=1e-7)
        return
    assert caught.value.status == status


def test_catalogue_coverage() -> None:
    """Given the catalogue, when coverage is checked, then each form exists or has a reason."""
    page = (ROOT / "python/README.md").read_text()
    exclusions = page.split("<!-- number-form-exclusions -->")[1].split(
        "<!-- /number-form-exclusions -->"
    )[0]
    header = (ROOT / "capi/include/ricemath_frame.h").read_text()
    with (ROOT / "docs/number-forms.tsv").open() as stream:
        for row in csv.DictReader(stream, delimiter="\t"):
            name = ("frame3d_" if row["module"] == "frame3d" else "") + row["function"]
            for form in ("f32", "ratio", "integer"):
                if row[form] == "-":
                    if name in SPECS:
                        assert not SPECS[name]["forms"][form]
                    continue
                if name not in SPECS:
                    assert f"`{name}`" in exclusions, (name, form)
                    continue
                entry = SPECS[name]["forms"][form]
                assert entry, (name, form)
                assert entry + "(" in header, (name, form)
                assert (name, form) in CASES
                assert callable(getattr(frame, name))
    assert "no fixed ratio ABI" in page


def test_mixed_exact_and_float() -> None:
    """Given mixed real types, when dispatched, then checked plain conversion preserves bits."""
    assert frame.fef_uniform(Fraction(1, 3), 2.0) == frame.fef_uniform(1 / 3, 2.0)
    with pytest.raises(ValueError, match="exactly representable"):
        frame.fef_uniform(2**53 + 1, 2.0)
    with pytest.raises(ValueError, match="exactly representable"):
        frame.fef_uniform(Fraction(2**53 + 1), 2.0)
    assert isinstance(frame.frame3d_amplify_p_delta_af(2**53 + 1, 1, 2), Fraction)


def test_denominator_zero_and_bool() -> None:
    """Given invalid real inputs, when converted, then they are refused."""
    with pytest.raises(ZeroDivisionError):
        frame.fef_uniform(Fraction(1, 0), 2)
    with pytest.raises(TypeError, match="bool"):
        frame.fef_uniform(w=True, l=2.0)
    with pytest.raises(TypeError, match="bool"):
        frame.fef_uniform_f32(w=True, l=2.0)
    with pytest.raises(TypeError, match="bool"):
        frame.section_forces([True] * 6, 1.0, 2.0, 3.0, 1.0)


def test_numpy_dispatch_and_range() -> None:
    """Given numpy singles, when dispatched, then all examples use f32 and overflow fails."""
    numpy = pytest.importorskip("numpy")
    for name, spec in SPECS.items():
        args = _arguments(name, "f32")
        singles = [
            vars(_numbers)["_map"](value, numpy.float32) if p[1] == "double" else value
            for p, value in zip(spec["params"], args, strict=True)
        ]
        assert getattr(frame, name)(*singles) == getattr(frame, name + "_f32")(*args), name
    with numpy.errstate(over="ignore"), pytest.raises(ValueError, match="f32 range"):
        frame.fef_uniform(numpy.float32(1e40), numpy.float32(2))
    with pytest.raises((ValueError, frame.FrameError)):
        frame.fef_uniform_f32(1e40, 2.0)


def test_plain_backend_and_signature() -> None:
    """Given floats, when called, then the selected backend keeps its signature and bits."""
    for name in SPECS:
        function = getattr(frame, name)
        args = _arguments(name, "plain")
        backend = inspect.unwrap(function)
        assert inspect.signature(function) == inspect.signature(backend)
        actual, expected = function(*args), backend(*args)
        assert [struct.pack("d", v) for v in _flat(actual)] == [
            struct.pack("d", v) for v in _flat(expected)
        ]
    assert not any(name.endswith(("_ratio", "_i64")) for name in vars(frame)["__all__"])


def test_no_optional_import() -> None:
    """Given numpy not loaded, when detecting singles, then numpy stays unloaded."""
    saved = sys.modules.pop("numpy", None)
    try:
        assert not vars(_numbers)["_float32"](1.0)
        frame.fef_uniform(1.0, 2.0)
        assert "numpy" not in sys.modules
    finally:
        if saved is not None:
            sys.modules["numpy"] = saved


def test_variable_arrays_and_models() -> None:
    """Given existing array and model ABIs, when singles are used, then f32 is selected."""
    numpy = pytest.importorskip("numpy")
    f = numpy.float32
    assert frame.fef_uniform(numpy.float64(1), numpy.float64(2)) == frame.fef_uniform(1.0, 2.0)
    assert frame.ldlt_solve([f(4), f(1), f(1), f(3)], [f(1), f(2)]) == frame.ldlt_solve_f32(
        [4.0, 1.0, 1.0, 3.0], [1.0, 2.0]
    )
    assert frame.frame3d_combine([[f(1), f(2)]], [f(3)]) == frame.frame3d_combine_f32(
        [[1.0, 2.0]], [3.0]
    )
    assert frame.half_bandwidth([f(4), f(1), f(1), f(3)], 2) == 1
    model = {
        "nodes": [(f(0), f(0)), (f(1), f(0))],
        "bars": [(0, 1, f(3), f(2))],
        "supports": [(0, (1, 1, 0), (f(0), f(0), f(0))), (1, (0, 1, 0), (f(0), f(0), f(0)))],
        "loads": [(1, (f(1), f(0), f(0)))],
    }
    work = [0.0] * frame.work_len(4)
    displacement, reaction = [0.0] * 4, [0.0] * 4
    frame.truss_solve(cast("_TrussModel", model), work, displacement, reaction)
    expected, expected_reaction = [0.0] * 4, [0.0] * 4
    frame.truss_solve_f32(cast("_TrussModel", model), work, expected, expected_reaction)
    assert displacement == expected
    assert reaction == expected_reaction
    with pytest.raises(ValueError, match="exactly representable"):
        frame.ldlt_solve([2**53 + 1], [1.0])
