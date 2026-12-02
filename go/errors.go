package frame

import (
	"errors"
	"fmt"
)

// Error categories support errors.Is, including through wrapping.
var (
	ErrInvalidInput = errors.New("invalid input")
	ErrUnstable     = errors.New("unstable")
	ErrNoValue      = errors.New("no value")
)

// InvalidInputError identifies an invalid argument and its cause.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// UnstableError identifies the global degree of freedom of a failed pivot.
type UnstableError struct{ Dof int }

func (e *UnstableError) Error() string {
	return fmt.Sprintf("unstable: the stiffness matrix is singular at dof %d", e.Dof)
}

// Is reports whether target is ErrUnstable.
func (e *UnstableError) Is(target error) bool { return target == ErrUnstable }

// NoValueError explains why a valid input produced no finite result.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
