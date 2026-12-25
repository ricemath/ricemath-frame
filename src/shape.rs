//! The macro and the helpers that write the `_u` and `_propagate` forms of the plain functions.

use crate::float::Float;
use crate::uncertain::{
    Field, PropagatedMany, Unavailable, Uncertain, UncertainError, flat, rows, single,
};

/// A flat array of outputs (identity).
pub(crate) fn flat_vec<D: Float, const M: usize>(r: [D; M]) -> [D; M] {
    r
}

/// A matrix of outputs as a flat array.
pub(crate) fn flat_mat<D: Float, const R: usize, const C: usize, const M: usize>(
    r: [[D; C]; R],
) -> [D; M] {
    flat(&r, D::ZERO)
}

/// One output as a flat array.
pub(crate) fn flat_one<D: Float>(r: D) -> [D; 1] {
    [r]
}

/// The outputs of a function with a vector result.
pub(crate) fn shape_vec<T: Float, const M: usize, const N: usize>(
    p: PropagatedMany<T, M, N>,
) -> [Field<T>; M] {
    p.outputs
}

/// The outputs of a function with a matrix result.
pub(crate) fn shape_mat<
    T: Float,
    const R: usize,
    const C: usize,
    const M: usize,
    const N: usize,
>(
    p: PropagatedMany<T, M, N>,
) -> [[Field<T>; C]; R] {
    rows(&p.outputs, Err(Unavailable { reason: "" }))
}

/// The output of a function with one output: an unavailable output is an error.
pub(crate) fn shape_one<T: Float, const N: usize>(
    p: PropagatedMany<T, 1, N>,
) -> Result<Uncertain<T>, UncertainError> {
    single(p).map(|s| s.output)
}

/// Writes the `_u` and the `_propagate` form of a plain function.
macro_rules! uncertain_fn {
    (
        module = $module:literal, plain = $plain:ident, u = $u:ident, propagate = $p:ident,
        inputs = [$($x:ident),+], n = $n:literal, m = $m:literal,
        limits = $lim:expr, ret = $ret:ty, flat = $flat:path, shape = $shape:expr,
        margs = $margs:literal, args = $args:literal, eargs = $eargs:literal,
        peek = $peek:literal, extra = [$($ex:ident : $ext:ty),*], uses = $uses:literal $(,)?
    ) => {
        #[doc = concat!("Gives the result of [`", stringify!($plain), "`] with its standard deviation.")]
        ///
        /// # Usage
        ///
        /// One [`Measured`](crate::uncertain::Measured) for each real input, in the order of the
        /// plain function. The value has the bits of the plain result. A `near_limit` warning
        /// means that an input is within 2 standard deviations of the end of its range.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`](crate::uncertain::UncertainError) with the plain error;
        /// an output without a finite slope is unavailable.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_frame::uncertain::Measured;
        #[doc = concat!(" ", $uses)]
        #[doc = concat!(" use ", $module, "::{", stringify!($plain), ", ", stringify!($u), "};")]
        #[doc = concat!(" let u = ", stringify!($u), "(", $margs, $eargs, ").unwrap();")]
        #[doc = concat!(" let plain = ", stringify!($plain), "(", $args, $eargs, ").unwrap();")]
        #[doc = concat!(" assert!(", $peek, ");")]
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("- [`", stringify!($plain), "`]: the plain call.")]
        #[doc = concat!("- [`", stringify!($p), "`]: arrays and a correlation matrix.")]
        pub fn $u<T: Float>(
            $($x: $crate::uncertain::Measured<T>,)+ $($ex: $ext,)*
        ) -> Result<$ret, $crate::uncertain::UncertainError> {
            let (values, std_dev) = $crate::uncertain::split([$($x),+]);
            let p = $p(values, std_dev, None, $($ex),*)?;
            ($shape)(p)
        }

        #[doc = concat!("Gives the result of [`", stringify!($plain), "`] and its gradient from arrays.")]
        ///
        /// # Usage
        ///
        /// `values` and `std_dev` hold one entry for each real input, in the order of the plain
        /// function. `correlation` is the identity when it is `None`. The gradient holds the
        /// partial derivative of every input, also of an exact input.
        ///
        /// # Errors
        ///
        /// [`UncertainError::BadStdDev`](crate::uncertain::UncertainError) naming the input,
        /// [`UncertainError::BadCorrelation`](crate::uncertain::UncertainError) for a matrix that
        /// is not symmetric, has a diagonal other than 1 or is not positive semidefinite, and the
        /// plain error.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" ", $uses)]
        #[doc = concat!(" use ", $module, "::", stringify!($p), ";")]
        #[doc = concat!(" let p = ", stringify!($p), "([", $args, "], [0.0; ", stringify!($n), "], None", $eargs, ").unwrap();")]
        #[doc = concat!(" assert_eq!(p.gradient.len(), ", stringify!($m), ");")]
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("- [`", stringify!($u), "`]: one `Measured` for each input.")]
        pub fn $p<T: Float>(
            values: [T; $n],
            std_dev: [T; $n],
            correlation: Option<&[[T; $n]; $n]>,
            $($ex: $ext,)*
        ) -> Result<$crate::uncertain::PropagatedMany<T, $m, $n>, $crate::uncertain::UncertainError> {
            fn body<D: Float>($($x: D,)+ $($ex: $ext,)*) -> Result<[D; $m], $crate::error::Error> {
                Ok($flat($plain($($x),+, $($ex),*)?))
            }
            let names = [$(stringify!($x)),+];
            let lim = |v: &[f64; $n]| -> [$crate::uncertain::Limit; $n] { ($lim)(v) };
            let limits = lim(&values.map(|v| v.to_f64()));
            if T::MANTISSA_DIGITS == 24 {
                $crate::uncertain::propagate::<T, $n, $m, true>(
                    &names, &limits, values, std_dev, correlation,
                    |xs| { let [$($x),+] = xs; body($($x),+, $($ex),*) },
                )
            } else {
                $crate::uncertain::propagate::<T, $n, $m, false>(
                    &names, &limits, values, std_dev, correlation,
                    |xs| { let [$($x),+] = xs; body($($x),+, $($ex),*) },
                )
            }
        }
    };
}
/// Writes the `_u` and the `_propagate` form of a plain function with array inputs: each array
/// entry is one real input (`call` is the private wrapper with flat scalars).
macro_rules! uncertain_flat {
    (
        module = $module:literal, plain = $plain:ident, call = $call:ident, u = $u:ident, propagate = $p:ident,
        inputs = [$($x:ident),+], n = $n:literal, m = $m:literal,
        limits = $lim:expr, ret = $ret:ty, flat = $flat:path, shape = $shape:expr,
        margs = $margs:literal, pargs = $pargs:literal, args = $args:literal, eargs = $eargs:literal,
        peek = $peek:literal, extra = [$($ex:ident : $ext:ty),*], uses = $uses:literal $(,)?
    ) => {
        #[doc = concat!("Gives the result of [`", stringify!($plain), "`] with its standard deviation.")]
        ///
        /// # Usage
        ///
        /// One [`Measured`](crate::uncertain::Measured) for each real input, in the order of the
        /// plain function; an array input gives one `Measured` for each entry. The value has the bits of the plain result. A `near_limit` warning
        /// means that an input is within 2 standard deviations of the end of its range.
        ///
        /// # Errors
        ///
        /// [`UncertainError::Plain`](crate::uncertain::UncertainError) with the plain error;
        /// an output without a finite slope is unavailable.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_frame::uncertain::Measured;
        #[doc = concat!(" ", $uses)]
        #[doc = concat!(" use ", $module, "::{", stringify!($plain), ", ", stringify!($u), "};")]
        #[doc = concat!(" let u = ", stringify!($u), "(", $margs, $eargs, ").unwrap();")]
        #[doc = concat!(" let plain = ", stringify!($plain), "(", $pargs, $eargs, ").unwrap();")]
        #[doc = concat!(" assert!(", $peek, ");")]
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("- [`", stringify!($plain), "`]: the plain call.")]
        #[doc = concat!("- [`", stringify!($p), "`]: arrays and a correlation matrix.")]
        pub fn $u<T: Float>(
            $($x: $crate::uncertain::Measured<T>,)+ $($ex: $ext,)*
        ) -> Result<$ret, $crate::uncertain::UncertainError> {
            let (values, std_dev) = $crate::uncertain::split([$($x),+]);
            let p = $p(values, std_dev, None, $($ex),*)?;
            ($shape)(p)
        }

        #[doc = concat!("Gives the result of [`", stringify!($plain), "`] and its gradient from arrays.")]
        ///
        /// # Usage
        ///
        /// `values` and `std_dev` hold one entry for each real input, in the order of the plain
        /// function. `correlation` is the identity when it is `None`. The gradient holds the
        /// partial derivative of every input, also of an exact input.
        ///
        /// # Errors
        ///
        /// [`UncertainError::BadStdDev`](crate::uncertain::UncertainError) naming the input,
        /// [`UncertainError::BadCorrelation`](crate::uncertain::UncertainError) for a matrix that
        /// is not symmetric, has a diagonal other than 1 or is not positive semidefinite, and the
        /// plain error.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" ", $uses)]
        #[doc = concat!(" use ", $module, "::", stringify!($p), ";")]
        #[doc = concat!(" let p = ", stringify!($p), "([", $args, "], [0.0; ", stringify!($n), "], None", $eargs, ").unwrap();")]
        #[doc = concat!(" assert_eq!(p.gradient.len(), ", stringify!($m), ");")]
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("- [`", stringify!($u), "`]: one `Measured` for each input.")]
        pub fn $p<T: Float>(
            values: [T; $n],
            std_dev: [T; $n],
            correlation: Option<&[[T; $n]; $n]>,
            $($ex: $ext,)*
        ) -> Result<$crate::uncertain::PropagatedMany<T, $m, $n>, $crate::uncertain::UncertainError> {
            fn body<D: Float>($($x: D,)+ $($ex: $ext,)*) -> Result<[D; $m], $crate::error::Error> {
                Ok($flat($call($($x),+, $($ex),*)?))
            }
            let names = [$(stringify!($x)),+];
            let lim = |v: &[f64; $n]| -> [$crate::uncertain::Limit; $n] { ($lim)(v) };
            let limits = lim(&values.map(|v| v.to_f64()));
            if T::MANTISSA_DIGITS == 24 {
                $crate::uncertain::propagate::<T, $n, $m, true>(
                    &names, &limits, values, std_dev, correlation,
                    |xs| { let [$($x),+] = xs; body($($x),+, $($ex),*) },
                )
            } else {
                $crate::uncertain::propagate::<T, $n, $m, false>(
                    &names, &limits, values, std_dev, correlation,
                    |xs| { let [$($x),+] = xs; body($($x),+, $($ex),*) },
                )
            }
        }
    };
}
pub(crate) use uncertain_flat;
pub(crate) use uncertain_fn;
