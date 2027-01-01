"""Coverage and boundary tests for number dispatch."""

from fractions import Fraction

import pyrmathframe as frame
import pytest


def test_exact_dispatch() -> None:
    """Given exact inputs, when amplified, then the result remains a fraction."""
    assert frame.frame3d_amplify_p_delta_af(Fraction(1, 3), 1, 4) == Fraction(4, 9)
    assert isinstance(frame.frame3d_amplify_p_delta_af(1, 1, 4), Fraction)


def test_large_rounded_integer() -> None:
    """Given an unrepresentable integer, when rounded, then conversion fails."""
    with pytest.raises((ValueError, OverflowError)):
        frame.fef_uniform(2**53 + 1, 2)
