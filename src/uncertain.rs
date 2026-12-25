//! Numbers with an uncertainty: the types and the propagation of the `_u` and `_propagate` forms.
//!
//! A plain call is unchanged. A `_u` call takes one [`Measured`] (value, standard deviation) for
//! each real input, in the order of the plain function, and returns the same value with a
//! standard deviation. The derivatives are exact: the plain function runs on a private number
//! type that carries its partial derivatives, so no formula is written twice.

use core::fmt;
use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::error::Error;
use crate::float::Float;

/// A measured number: a value and its standard deviation (a difference for a temperature).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Makes a measured number. The value is not checked: the function that receives it checks
    /// the range, as the plain call does.
    ///
    /// # Usage
    ///
    /// `std_dev` has the unit of `value`; 0 means an exact input.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_frame::uncertain::Measured;
    /// assert!(Measured::new(2.0_f64, 0.1).is_ok());
    /// assert!(Measured::new(2.0_f64, -0.1).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::exact`]: an input with `std_dev` 0.
    ///
    /// # References
    /// - Method: `docs/methods/uncertain.md`, section `measurednew`.
    /// - Kind: definition.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// Makes an exact input (`std_dev` 0).
    ///
    /// # Usage
    ///
    /// Use it for an input without uncertainty.
    ///
    /// # Errors
    ///
    /// None: the call cannot fail.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_frame::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::new`]: an input with a `std_dev`.
    ///
    /// # References
    /// - Method: `docs/methods/uncertain.md`, section `measuredexact`.
    /// - Kind: definition.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Reads the nominal value.
    ///
    /// # Errors
    ///
    /// None: the call cannot fail.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_frame::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).value(), 3.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::std_dev`]: the standard deviation.
    ///
    /// # References
    /// - Method: `docs/methods/uncertain.md`, section `measured`.
    /// - Kind: definition.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Reads the standard deviation.
    ///
    /// # Errors
    ///
    /// None: the call cannot fail.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_frame::uncertain::Measured;
    /// assert_eq!(Measured::new(3.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::value`]: the value.
    ///
    /// # References
    /// - Method: `docs/methods/uncertain.md`, section `measured`.
    /// - Kind: definition.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations of an input leaves its range.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation and an optional warning.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value (the bits of the plain result).
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output without a correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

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
    f: impl Fn([Dual<N, S>; N]) -> Result<[Dual<N, S>; M], Error>,
) -> Result<PropagatedMany<T, M, N>, UncertainError> {
    for (u, name) in std_dev.iter().zip(names.iter()) {
        if !(u.is_finite() && *u >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let mut x = [Dual::<N, S>::constant(0.0); N];
    for (i, (xi, v)) in x.iter_mut().zip(values.iter()).enumerate() {
        *xi = Dual::<N, S>::from_f64(v.to_f64());
        if let Some(slot) = xi.d.get_mut(i) {
            *slot = 1.0;
        }
    }
    let out = f(x)?;
    let u: [f64; N] = core::array::from_fn(|i| std_dev.get(i).map_or(0.0, |s| s.to_f64()));
    let mut warning = None;
    for ((name, lim), (xi, ui)) in names.iter().zip(limits.iter()).zip(x.iter().zip(u.iter())) {
        if warning.is_none() && *ui > 0.0 && lim.leaves(xi.v, *ui) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
        }
    }
    let mut gradient = [[T::ZERO; N]; M];
    let mut outputs = [Err(Unavailable { reason: "" }); M];
    for ((g_out, o), dual) in gradient.iter_mut().zip(outputs.iter_mut()).zip(out.iter()) {
        for (g, d) in g_out.iter_mut().zip(dual.d.iter()) {
            *g = T::from_f64(*d);
        }
        let mut var = 0.0;
        let mut no_slope = false;
        for (i, (gi, ui)) in dual.d.iter().zip(u.iter()).enumerate() {
            no_slope |= !gi.is_finite() && *ui > 0.0;
            for (j, (gj, uj)) in dual.d.iter().zip(u.iter()).enumerate() {
                let r = match correlation {
                    Some(c) => c
                        .get(i)
                        .and_then(|row| row.get(j))
                        .map_or(0.0, |v| v.to_f64()),
                    None => f64::from(u8::from(i == j)),
                };
                var += gi * gj * ui * uj * r;
            }
        }
        *o = if no_slope || !var.is_finite() {
            Err(Unavailable {
                reason: "an input with std_dev > 0 has no finite single slope here",
            })
        } else {
            Ok(Uncertain {
                value: T::from_f64(dual.v),
                std_dev: T::from_f64(Float::sqrt(var.max(0.0))),
                warning,
            })
        };
    }
    Ok(PropagatedMany { outputs, gradient })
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
pub(crate) fn split<T: Float, const N: usize>(m: [Measured<T>; N]) -> ([T; N], [T; N]) {
    (m.map(|x| x.value), m.map(|x| x.std_dev))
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
