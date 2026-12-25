# Methods of src/uncertain.rs

## Measured::new

Makes an input value with a standard deviation.

Steps: if `std_dev` is finite and `>= 0` the result is `Measured { value, std_dev }`; otherwise `UncertainError::BadStdDev`. The value is not tested here.

Definition: a measured input is a pair of a value and a non-negative standard deviation; the function stores the pair after the test above.

## Measured::exact

Makes an exact input: `Measured { value, std_dev: 0 }`. No error.

Definition: an input without uncertainty is a measured input with the standard deviation 0.

## Measured::*

The plain accessors `value()` and `std_dev()` give the stored value and the stored standard deviation. No calculation, no error.

Definition: an accessor returns the field of the pair that `Measured::new` stores.
