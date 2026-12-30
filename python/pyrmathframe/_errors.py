"""Errors that carry the status and the detail of a failed C call."""

from __future__ import annotations

from ._native import LIB, ErrorDetail

_FLAGS = (("expected", 1), ("found", 2), ("index", 4), ("expected_value", 8), ("found_value", 16))


class FrameError(Exception):
    """A C call failed; the fields copy the status code and the detail."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        """Keep the status, the kind and the detail fields of one call."""
        self.status = status
        self.kind = LIB.rm_frame_error_kind(status)
        self.kind_name = LIB.rm_frame_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for field, flag in _FLAGS:
            setattr(self, field, getattr(detail, field) if detail.set & flag else None)
        super().__init__(f"{self.kind_name} ({status}): {self.name}: {self.reason}")


class InvalidInputError(FrameError, ValueError):
    """An input is invalid."""


class UnstableError(FrameError, ArithmeticError):
    """The model is unstable."""


class NoValueError(FrameError, ArithmeticError):
    """No finite result exists."""


class NullPointerError(FrameError, ValueError):
    """A required pointer is null."""


class PanicError(FrameError, RuntimeError):
    """The core call panicked."""


class UnknownError(FrameError, RuntimeError):
    """An unrecognized core error."""


class BadStdDevError(FrameError, ValueError):
    """A std_dev is negative, infinite or NaN; `name` is the input."""


class BadCorrelationError(FrameError, ValueError):
    """The correlation matrix is not valid."""


class UnavailableError(FrameError, ArithmeticError):
    """Every output is unavailable: no correct std_dev exists."""


UNCERTAIN_KINDS: dict[int, type[FrameError]] = {
    7: BadStdDevError,
    8: BadCorrelationError,
    9: UnavailableError,
}

KINDS: dict[int, type[FrameError]] = {
    1: InvalidInputError,
    2: UnstableError,
    3: NoValueError,
    4: NullPointerError,
    5: PanicError,
}


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the class of the status kind when the code is not zero."""
    if code:
        raise KINDS.get(LIB.rm_frame_error_kind(code), UnknownError)(code, detail)
