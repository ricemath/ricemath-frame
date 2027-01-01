//! Numbers with an uncertainty: the types and the propagation of the `_u` and `_propagate` forms.
//!
//! The types `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are the
//! shared types of `ricemath-core` (module `measured`), used by all ricemath libraries.
//!
//! A plain call is unchanged. A `_u` call takes one [`Measured`] (value, standard deviation) for
//! each real input, in the order of the plain function, and returns the same value with a
//! standard deviation. The derivatives are exact: the plain function runs on a private number
//! type that carries its partial derivatives, so no formula is written twice.

use core::fmt;
use core::ops::{Add, Div, Mul, Neg, Sub};

use num_core::measured::UncertainError as SharedError;

use crate::error::Error;
use crate::float::Float;

pub use num_core::Fraction;
pub use num_core::measured::{
    Field, Measured, MeasuredFloat, Unavailable, Uncertain, Warning, WarningKind,
};

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A `std_dev` is negative, infinite or NaN; `input` names it (empty for [`Measured::new`]).
    BadStdDev {
        /// The input.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gave this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<SharedError> for UncertainError {
    fn from(e: SharedError) -> Self {
        match e {
            SharedError::BadStdDev { input } => Self::BadStdDev { input },
            SharedError::BadCorrelation { reason } => Self::BadCorrelation { reason },
            SharedError::Unavailable(u) => Self::Unavailable(u),
            _ => Self::BadStdDev { input: "" },
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivative for every input, an exact input too.
    pub gradient: [T; N],
}

/// The result of a `_propagate` form with `M` outputs and `N` inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropagatedMany<T, const M: usize, const N: usize> {
    /// The outputs.
    pub outputs: [Field<T>; M],
    /// `gradient[m][n]`: the partial derivative of output `m` for input `n`.
    pub gradient: [[T; N]; M],
}

/// A number with its `N` partial derivatives. `S` is true when the type calculates for `f32`.
#[derive(Clone, Copy)]
pub(crate) struct Dual<const N: usize, const S: bool> {
    v: f64,
    d: [f64; N],
}

impl<const N: usize, const S: bool> Dual<N, S> {
    fn constant(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }
    fn chain(v: f64, a: &Self, scale: f64) -> Self {
        let mut d = [0.0; N];
        for (o, x) in d.iter_mut().zip(a.d.iter()) {
            *o = x * scale;
        }
        Self { v, d }
    }
}

impl<const N: usize, const S: bool> fmt::Debug for Dual<N, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.v)
    }
}
impl<const N: usize, const S: bool> fmt::Display for Dual<N, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.v)
    }
}
impl<const N: usize, const S: bool> PartialEq for Dual<N, S> {
    fn eq(&self, o: &Self) -> bool {
        self.v == o.v
    }
}
impl<const N: usize, const S: bool> PartialOrd for Dual<N, S> {
    fn partial_cmp(&self, o: &Self) -> Option<core::cmp::Ordering> {
        self.v.partial_cmp(&o.v)
    }
}
impl<const N: usize, const S: bool> Add for Dual<N, S> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let mut d = self.d;
        for (x, y) in d.iter_mut().zip(o.d.iter()) {
            *x += y;
        }
        Self { v: self.v + o.v, d }
    }
}
impl<const N: usize, const S: bool> Sub for Dual<N, S> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        let mut d = self.d;
        for (x, y) in d.iter_mut().zip(o.d.iter()) {
            *x -= y;
        }
        Self { v: self.v - o.v, d }
    }
}
impl<const N: usize, const S: bool> Mul for Dual<N, S> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let mut d = [0.0; N];
        for ((r, x), y) in d.iter_mut().zip(self.d.iter()).zip(o.d.iter()) {
            *r = x * o.v + self.v * y;
        }
        Self { v: self.v * o.v, d }
    }
}
impl<const N: usize, const S: bool> Div for Dual<N, S> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        let mut d = [0.0; N];
        for ((r, x), y) in d.iter_mut().zip(self.d.iter()).zip(o.d.iter()) {
            *r = (x - q * y) / o.v;
        }
        Self { v: q, d }
    }
}
impl<const N: usize, const S: bool> Neg for Dual<N, S> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::chain(-self.v, &self, -1.0)
    }
}

impl<const N: usize, const S: bool> Float for Dual<N, S> {
    const ZERO: Self = Self {
        v: 0.0,
        d: [0.0; N],
    };
    const ONE: Self = Self {
        v: 1.0,
        d: [0.0; N],
    };
    const TWO: Self = Self {
        v: 2.0,
        d: [0.0; N],
    };
    const HALF: Self = Self {
        v: 0.5,
        d: [0.0; N],
    };
    const EPSILON: Self = Self {
        v: if S {
            1.192_092_895_507_812_5e-7
        } else {
            f64::EPSILON
        },
        d: [0.0; N],
    };
    const MAX: Self = Self {
        v: if S {
            3.402_823_466_385_288_6e38
        } else {
            f64::MAX
        },
        d: [0.0; N],
    };
    const MIN_POSITIVE: Self = Self {
        v: if S {
            1.175_494_350_822_287_5e-38
        } else {
            f64::MIN_POSITIVE
        },
        d: [0.0; N],
    };
    const MANTISSA_DIGITS: u32 = if S { 24 } else { 53 };

    fn from_f64(v: f64) -> Self {
        if S {
            Self::constant(<f32 as Float>::from_f64(v).to_f64())
        } else {
            Self::constant(v)
        }
    }
    fn to_f64(self) -> f64 {
        self.v
    }
    fn abs(self) -> Self {
        let scale = if self.v < 0.0 { -1.0 } else { 1.0 };
        Self::chain(Float::abs(self.v), &self, scale)
    }
    fn sqrt(self) -> Self {
        let r = Float::sqrt(self.v);
        Self::chain(r, &self, 0.5 / r)
    }
    fn hypot(self, y: Self) -> Self {
        let h = Float::hypot(self.v, y.v);
        let mut d = [0.0; N];
        for ((r, a), b) in d.iter_mut().zip(self.d.iter()).zip(y.d.iter()) {
            *r = (self.v * a + y.v * b) / h;
        }
        Self { v: h, d }
    }
    fn is_finite(self) -> bool {
        self.v.is_finite()
    }
}

/// The allowed range of an input: each bound is a value and whether the bound is excluded.
#[derive(Clone, Copy)]
pub(crate) struct Limit {
    pub(crate) lo: Option<(f64, bool)>,
    pub(crate) hi: Option<(f64, bool)>,
}

impl Limit {
    /// No range.
    pub(crate) const NONE: Self = Self { lo: None, hi: None };
    /// Greater than 0.
    pub(crate) const POSITIVE: Self = Self {
        lo: Some((0.0, true)),
        hi: None,
    };
    /// Between `lo` and `hi`, each bound excluded (`true`) or not.
    pub(crate) fn between(lo: f64, lo_open: bool, hi: f64, hi_open: bool) -> Self {
        Self {
            lo: Some((lo, lo_open)),
            hi: Some((hi, hi_open)),
        }
    }
    fn leaves(&self, v: f64, u: f64) -> bool {
        let (low, high) = (v - 2.0 * u, v + 2.0 * u);
        self.lo
            .is_some_and(|(b, open)| low < b || (open && low <= b))
            || self
                .hi
                .is_some_and(|(b, open)| high > b || (open && high >= b))
    }
}

fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).and_then(|r| r.get(j)).copied().unwrap_or(0.0)
}

fn set<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(x) = m.get_mut(i).and_then(|r| r.get_mut(j)) {
        *x = v;
    }
}

fn check_correlation<T: Float, const N: usize>(r: &[[T; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    let mut m = [[0.0_f64; N]; N];
    for (mi, ri) in m.iter_mut().zip(r.iter()) {
        for (x, y) in mi.iter_mut().zip(ri.iter()) {
            *x = y.to_f64();
            if !x.is_finite() {
                return bad("must hold finite values");
            }
        }
    }
    for i in 0..N {
        for j in 0..N {
            let (a, b) = (at(&m, i, j), at(&m, j, i));
            if (a - b).abs() > 0.0 {
                return bad("is not symmetric");
            }
            if i == j && (a - 1.0).abs() > 0.0 {
                return bad("must have 1 on the diagonal");
            }
            if a.abs() > 1.0 {
                return bad("must have values in [-1, 1]");
            }
        }
    }
    // Cholesky that allows a pivot of 0: the matrix must be positive semidefinite.
    let tol = 1e-9;
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut s = at(&m, j, j);
        for k in 0..j {
            s -= at(&l, j, k) * at(&l, j, k);
        }
        if s < -tol {
            return bad("is not positive semidefinite");
        }
        let piv = if s > tol { Float::sqrt(s) } else { 0.0 };
        for i in j..N {
            let mut t = at(&m, i, j);
            for k in 0..j {
                t -= at(&l, i, k) * at(&l, j, k);
            }
            if piv > 0.0 {
                set(&mut l, i, j, t / piv);
            } else if t.abs() > tol {
                return bad("is not positive semidefinite");
            }
        }
    }
    Ok(())
}

/// Runs `f` on numbers that carry derivatives and builds the outputs with their `std_dev`.
pub(crate) fn propagate<T: Float, const N: usize, const M: usize, const S: bool>(
    names: &[&'static str; N],
    limits: &[Limit; N],
    values: [T; N],
    std_dev: [T; N],
    correlation: Option<&[[T; N]; N]>,
    f: impl Fn([Dual<1, S>; N]) -> Result<[Dual<1, S>; M], Error>,
) -> Result<PropagatedMany<T, M, N>, UncertainError> {
    for (u, name) in std_dev.iter().zip(names.iter()) {
        if !(u.is_finite() && *u >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    // One slope at a time: a number carries 1 derivative, not `N`. Each slope is the same
    // forward-mode sum as with `N` derivatives, so the bits do not change; the stack holds
    // `M` numbers of 16 bytes, not `M` numbers of `8 + 8 N` bytes.
    let xv: [f64; N] = core::array::from_fn(|i| {
        Dual::<1, S>::from_f64(values.get(i).map_or(0.0, |v| v.to_f64())).v
    });
    let mut slope = [[0.0_f64; N]; M];
    let mut val = [0.0_f64; M];
    for k in 0..N {
        let x: [Dual<1, S>; N] = core::array::from_fn(|i| Dual::<1, S> {
            v: xv.get(i).copied().unwrap_or(0.0),
            d: [f64::from(u8::from(i == k))],
        });
        let out = f(x)?;
        for ((sl, v), dual) in slope.iter_mut().zip(val.iter_mut()).zip(out.iter()) {
            if let Some(slot) = sl.get_mut(k) {
                *slot = dual.d.first().copied().unwrap_or(0.0);
            }
            *v = dual.v;
        }
    }
    let u: [f64; N] = core::array::from_fn(|i| std_dev.get(i).map_or(0.0, |s| s.to_f64()));
    let mut warning = None;
    for ((name, lim), (xi, ui)) in names.iter().zip(limits.iter()).zip(xv.iter().zip(u.iter())) {
        if warning.is_none() && *ui > 0.0 && lim.leaves(*xi, *ui) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
        }
    }
    let mut gradient = [[T::ZERO; N]; M];
    let mut outputs = [Err(Unavailable { reason: "" }); M];
    for (((g_out, o), dd), v) in gradient
        .iter_mut()
        .zip(outputs.iter_mut())
        .zip(slope.iter())
        .zip(val.iter())
    {
        for (g, d) in g_out.iter_mut().zip(dd.iter()) {
            *g = T::from_f64(*d);
        }
        let mut no_slope = false;
        for (gi, ui) in dd.iter().zip(u.iter()) {
            no_slope |= !gi.is_finite() && *ui > 0.0;
        }
        let sd = combined_std_dev(dd, &u, |i, j| match correlation {
            Some(c) => c
                .get(i)
                .and_then(|row| row.get(j))
                .map_or(0.0, |v| v.to_f64()),
            None => f64::from(u8::from(i == j)),
        });
        *o = if no_slope || !sd.is_finite() {
            Err(Unavailable {
                reason: "an input with std_dev > 0 has no finite single slope here",
            })
        } else {
            Ok(Uncertain {
                value: T::from_f64(*v),
                std_dev: T::from_f64(sd),
                warning,
            })
        };
    }
    Ok(PropagatedMany { outputs, gradient })
}

/// The standard deviation of one output from its slopes `dd`, the input deviations `u` and the
/// correlation `r`. A term with a zero deviation or a zero correlation adds nothing. When the plain
/// sum is not finite, the terms are scaled by `m`, the largest `|slope * deviation|`; a NaN or an
/// infinite result is returned as NaN, so that the caller gives an error and never a zero.
fn combined_std_dev(dd: &[f64], u: &[f64], r: impl Fn(usize, usize) -> f64) -> f64 {
    let mut var = 0.0;
    for (i, (gi, ui)) in dd.iter().zip(u.iter()).enumerate() {
        for (j, (gj, uj)) in dd.iter().zip(u.iter()).enumerate() {
            let c = r(i, j);
            if *ui == 0.0 || *uj == 0.0 || c == 0.0 {
                continue;
            }
            var += gi * gj * ui * uj * c;
        }
    }
    if var.is_finite() {
        return f64::sqrt(var.max(0.0));
    }
    let m = dd
        .iter()
        .zip(u.iter())
        .filter(|(_, s)| **s != 0.0)
        .map(|(g, s)| (g * s).abs())
        .fold(0.0, f64::max);
    if !m.is_finite() || m == 0.0 {
        return f64::NAN;
    }
    let mut scaled = 0.0;
    for (i, (gi, ui)) in dd.iter().zip(u.iter()).enumerate() {
        for (j, (gj, uj)) in dd.iter().zip(u.iter()).enumerate() {
            let c = r(i, j);
            if *ui == 0.0 || *uj == 0.0 || c == 0.0 {
                continue;
            }
            scaled += (gi * ui / m) * (gj * uj / m) * c;
        }
    }
    if !scaled.is_finite() {
        return f64::NAN;
    }
    m * f64::sqrt(scaled.max(0.0))
}

#[cfg(test)]
mod combined_std_dev_tests {
    use super::combined_std_dev;

    fn identity(i: usize, j: usize) -> f64 {
        f64::from(u8::from(i == j))
    }

    // Given slopes [1e200, 1] and deviations [0, 1] with no correlation, when the standard
    // deviation is combined, then it is 1 (the zero-deviation term adds nothing, no NaN).
    #[test]
    fn given_zero_deviation_with_huge_slope_then_true_value() {
        let sd = combined_std_dev(&[1e200, 1.0], &[0.0, 1.0], identity);
        assert_eq!(sd, 1.0);
    }

    // Given slopes [1e200, 1e200], deviations [1, 1] and correlation -0.5, when it is combined,
    // then it is 1e200 within rounding, never 0.
    #[test]
    fn given_large_slopes_negative_correlation_then_large_value() {
        let r = |i: usize, j: usize| if i == j { 1.0 } else { -0.5 };
        let sd = combined_std_dev(&[1e200, 1e200], &[1.0, 1.0], r);
        assert!(sd.is_finite());
        assert!((sd / 1e200 - 1.0).abs() < 1e-12, "got {sd}");
    }

    // Given ordinary slopes [3, 4] and deviations [1, 1] with no correlation, when it is combined,
    // then it is 5 as before.
    #[test]
    fn given_ordinary_values_then_unchanged() {
        let sd = combined_std_dev(&[3.0, 4.0], &[1.0, 1.0], identity);
        assert_eq!(sd, 5.0);
    }
}

/// The one output of a single-output function, or its error.
pub(crate) fn single<T: Float, const N: usize>(
    p: PropagatedMany<T, 1, N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let g = p.gradient.first().copied().unwrap_or([T::ZERO; N]);
    match p.outputs.first() {
        Some(Ok(output)) => Ok(Propagated {
            output: *output,
            gradient: g,
        }),
        Some(Err(u)) => Err(UncertainError::Unavailable(*u)),
        None => Err(UncertainError::Unavailable(Unavailable {
            reason: "no output",
        })),
    }
}

/// Splits `Measured` inputs into value and `std_dev` arrays.
pub(crate) fn split<T: Float + MeasuredFloat, const N: usize>(
    m: [Measured<T>; N],
) -> ([T; N], [T; N]) {
    (m.map(|x| x.value()), m.map(|x| x.std_dev()))
}

/// A flat array of `M` items as a matrix of `R` rows.
pub(crate) fn rows<T: Copy, const R: usize, const C: usize, const M: usize>(
    flat: &[T; M],
    fill: T,
) -> [[T; C]; R] {
    let mut out = [[fill; C]; R];
    for (o, v) in out.iter_mut().flatten().zip(flat.iter()) {
        *o = *v;
    }
    out
}

/// A matrix as a flat array of `M` items.
pub(crate) fn flat<D: Copy, const R: usize, const C: usize, const M: usize>(
    m: &[[D; C]; R],
    fill: D,
) -> [D; M] {
    let mut out = [fill; M];
    for (o, v) in out.iter_mut().zip(m.iter().flatten()) {
        *o = *v;
    }
    out
}
