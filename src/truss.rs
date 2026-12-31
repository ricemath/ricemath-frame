//! Linear elastic analysis of a plane truss: displacements, reactions and bar forces.
//!
//! The specification is in `spec/truss.yaml` and the tests are in `tests/truss.rs`.
//! Initial strains and settlements are specified in `spec/truss_imposed.yaml`.
//!
//! The model is `crate::model::Truss` (nodes, bars, supports, nodal loads). A node has the
//! degrees of freedom `ux, uy`: global index `2 * node + j`. Results go into caller slices:
//! `disp` and `react` hold one value per degree of freedom (`n = truss.dofs()`), `work` holds
//! at least `crate::model::work_len(n) = n * (n + 1)` values, and `out` of `bar_forces` one
//! value per bar (tension positive). The reaction of a fixed component is the force that
//! the support applies to the node; of a spring component `-spring * u`; of a free
//! component 0.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn truss_solve<T: Float>(truss: &Truss<'_, T>, work: &mut [T], disp: &mut [T],
//!     react: &mut [T]) -> Result<(), Error>
//! pub fn bar_forces<T: Float>(truss: &Truss<'_, T>, disp: &[T], out: &mut [T])
//!     -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/truss.yaml` | `truss_solve`, `bar_forces` | `values.tsv truss_solve`, `bar_forces` |
//!
//! Input rules (checked first, in this order): `truss.check()` (names `nodes`, `bars`,
//! `supports`, `loads`); then `truss_solve`: `crate::model::check_slices(n, work, disp,
//! react)` (`work`, `disp`, `react`); `bar_forces`: `disp.len() == n` (`disp`),
//! `out.len() == truss.bars.len()` (`out`). A mechanism: `Error::Unstable { dof }` with the
//! global degree of freedom of the failed pivot. A result that is not finite:
//! `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, function `solve`; the order of the sums matters):
//!
//! ```text
//! 1. fixed[d] = OR of the fix flags of every support of the node; spring[d] = the sum of
//!    the springs (in the order of the supports). The free degrees of freedom in index
//!    order get the numbers 0..nf.
//! 2. K = work[0 .. nf*nf] (row-major, set to 0), rhs = work[nf*nf .. nf*nf + nf] (set to 0).
//! 3. For each bar in order: kg = crate::element::truss_global_stiffness(e, area, start node,
//!    end node), dof list [2s, 2s+1, 2e, 2e+1]; add kg[a][b] to K for each pair of free dofs.
//! 4. For each load in order: add force[j] to rhs at each free dof of its node.
//! 5. Add spring[d] to the diagonal of K for each free dof d.
//! 6. crate::linalg::ldlt_solve(K, rhs); Unstable { dof: j } becomes Unstable { dof: the
//!    global index of free number j }.
//! 7. disp: the solution at the free dofs, 0 at the fixed dofs.
//! 8. react = 0; for each bar in order: (c, s, l) = crate::element::direction; p = e * (area /
//!    l); force = p * (c * (u2x - u1x) + s * (u2y - u1y)); add [-(c * force), -(s * force),
//!    c * force, s * force] to react at its fixed dofs. Then for each load in order subtract
//!    force[j] at its fixed dofs. Then react[d] = -(spring[d] * disp[d]) at each free dof.
//! bar_forces: force of step 8 for each bar.
//! ```

use crate::element::{direction, truss_global_stiffness};
use crate::error::{Error, check_finite, invalid, values};
use crate::float::Float;
use crate::linalg::ldlt_solve;
use crate::model::{Bar, Truss, check_slices};

fn fixed<T: Float>(t: &Truss<'_, T>, d: usize) -> bool {
    t.supports
        .iter()
        .any(|s| s.node == d / 2 && s.fix.get(d % 2).copied().unwrap_or(false))
}

fn spring<T: Float>(t: &Truss<'_, T>, d: usize) -> T {
    t.supports
        .iter()
        .filter(|s| s.node == d / 2)
        .fold(T::ZERO, |sum, s| {
            sum + s.spring.get(d % 2).copied().unwrap_or(T::ZERO)
        })
}

fn free<T: Float>(t: &Truss<'_, T>, d: usize) -> Option<usize> {
    (!fixed(t, d)).then(|| (0..d).filter(|&i| !fixed(t, i)).count())
}

fn get<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}

fn add<T: Float>(a: &mut [T], i: usize, v: T) {
    if let Some(x) = a.get_mut(i) {
        *x = *x + v;
    }
}

fn ends<T: Float>(t: &Truss<'_, T>, b: &Bar<T>) -> ([T; 2], [T; 2]) {
    (
        t.nodes.get(b.start).copied().unwrap_or([T::ZERO; 2]),
        t.nodes.get(b.end).copied().unwrap_or([T::ZERO; 2]),
    )
}

fn axial<T: Float>(t: &Truss<'_, T>, b: &Bar<T>, u: &[T], strain: T) -> Result<[T; 3], Error> {
    let (start, end) = ends(t, b);
    let (c, s, l) = direction(start, end)?;
    let p = b.e * (b.area / l);
    let force = p
        * (c * (get(u, 2 * b.end) - get(u, 2 * b.start))
            + s * (get(u, 2 * b.end + 1) - get(u, 2 * b.start + 1)));
    let force = if strain == T::ZERO {
        force
    } else {
        force - b.e * b.area * strain
    };
    values([c, s, force])
}

/// Tells you how a whole truss moves under its loads, and what force each support gives. Use
/// it when all members are pinned bars.
///
/// Solves the free stiffness equations `K u = P`, then recovers support reactions.
///
/// # Usage
///
/// Use for displacements and reactions of a stable plane truss; use
/// [`crate::frame_solve`] for bending members. Supply a valid [`Truss`]: finite node
/// coordinates, positive finite bar modulus (force/length²) and area (length²),
/// valid node indices, nonnegative finite springs (force/length), and finite nodal forces.
/// Use consistent units; trusses accept neither moments nor rotational supports.
/// For `n = truss.dofs()`, `work` needs at least `work_len(n)` entries (see [`crate::work_len`]);
/// `disp` and `react` need exactly `n`, ordered `[ux, uy]` per node, in length and force units.
/// Prefer `f64` for mixed areas: the spec's mixed truss fails the pivot test in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `nodes`, `bars`, `supports`, or `loads`
/// (see [`Truss::check`]), then short `work` or incorrect `disp` or `react` lengths.
/// [`Error::Unstable`] for a failed stiffness pivot (a mechanism or insufficient
/// restraint), with its global degree of freedom. [`Error::NoValue`] for nonfinite
/// computed displacements, reactions, or element results.
///
/// # Examples
///
/// ```
/// use ricemath_frame::{Truss, Support, NodalLoad};
/// use ricemath_frame::truss_solve;
/// let supports = [Support { node: 0, fix: [false; 3], spring: [2.0, 4.0, 0.0] }];
/// let loads = [NodalLoad { node: 0, force: [6.0, 8.0, 0.0] }];
/// let t = Truss { nodes: &[[0.0_f64, 0.0]], bars: &[], supports: &supports, loads: &loads };
/// let (mut w, mut u, mut r) = ([0.0; 6], [0.0; 2], [0.0; 2]);
/// truss_solve(&t, &mut w, &mut u, &mut r).unwrap();
/// assert_eq!(u, [3.0, 2.0]);
/// assert_eq!(r, [-6.0, -8.0]);
/// ```
///
/// # How it fits
///
/// Check the model with [`Truss::check`] and size the lists with
/// [`Truss::dofs`] and [`work_len`](crate::work_len). Then call
/// [`bar_forces`] with the `disp` result. For beams that bend use
/// [`frame_solve`](crate::frame_solve). The method is the [direct stiffness
/// method](https://en.wikipedia.org/wiki/Direct_stiffness_method).
///
/// # See also
///
/// [`bar_forces`] recovers axial forces from displacements; [`crate::frame_solve`]
/// includes bending; [`crate::work_len`] sizes caller workspace.
///
/// # References
/// - Method: `docs/methods/truss.md`, section `truss_solve`.
/// - Kind: derived.
pub fn truss_solve<T: Float>(
    truss: &Truss<'_, T>,
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(), Error> {
    truss.check()?;
    let n = truss.dofs();
    check_slices(n, work, disp, react)?;
    solve(truss, &[], &[], work, disp, react)
}

fn solve<T: Float>(
    truss: &Truss<'_, T>,
    strain: &[T],
    prescribed: &[T],
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(), Error> {
    let n = truss.dofs();
    let nf = (0..n).filter(|&d| !fixed(truss, d)).count();
    let (k, tail) = work.split_at_mut(nf * nf);
    let (rhs, _) = tail.split_at_mut(nf);
    k.fill(T::ZERO);
    rhs.fill(T::ZERO);
    for (index, b) in truss.bars.iter().enumerate() {
        let (start, end) = ends(truss, b);
        let kg = truss_global_stiffness(b.e, b.area, start, end)?;
        let dofs = [2 * b.start, 2 * b.start + 1, 2 * b.end, 2 * b.end + 1];
        let [c, s, force] = if get(strain, index) == T::ZERO {
            [T::ZERO; 3]
        } else {
            axial(truss, b, &[], get(strain, index))?
        };
        for ((&d, row), load) in
            dofs.iter()
                .zip(kg)
                .zip([-c * force, -s * force, c * force, s * force])
        {
            if let Some(i) = free(truss, d) {
                if load != T::ZERO {
                    add(rhs, i, -load);
                }
                for (&e, value) in dofs.iter().zip(row) {
                    if let Some(j) = free(truss, e) {
                        add(k, i * nf + j, value);
                    } else if get(prescribed, e) != T::ZERO {
                        add(rhs, i, -(value * get(prescribed, e)));
                    }
                }
            }
        }
    }
    for load in truss.loads {
        for (j, &force) in load.force.iter().take(2).enumerate() {
            if let Some(i) = free(truss, 2 * load.node + j) {
                add(rhs, i, force);
            }
        }
    }
    for d in 0..n {
        if let Some(i) = free(truss, d) {
            add(k, i * nf + i, spring(truss, d));
        }
    }
    ldlt_solve(k, rhs).map_err(|e| match e {
        Error::Unstable { dof } => Error::Unstable {
            dof: (0..n).filter(|&d| !fixed(truss, d)).nth(dof).unwrap_or(n),
        },
        other => other,
    })?;
    for (d, u) in disp.iter_mut().enumerate() {
        *u = free(truss, d).map_or(get(prescribed, d), |i| get(rhs, i));
        values([*u])?;
    }
    recover(truss, strain, disp, react)
}
fn recover<T: Float>(t: &Truss<'_, T>, strain: &[T], u: &[T], r: &mut [T]) -> Result<(), Error> {
    r.fill(T::ZERO);
    for (index, b) in t.bars.iter().enumerate() {
        let [c, s, force] = axial(t, b, u, get(strain, index))?;
        for (d, value) in [2 * b.start, 2 * b.start + 1, 2 * b.end, 2 * b.end + 1]
            .into_iter()
            .zip([-(c * force), -(s * force), c * force, s * force])
        {
            if fixed(t, d) {
                add(r, d, value);
            }
        }
    }
    for load in t.loads {
        for (j, &force) in load.force.iter().take(2).enumerate() {
            let d = 2 * load.node + j;
            if fixed(t, d) {
                add(r, d, -force);
            }
        }
    }
    for (d, r) in r.iter_mut().enumerate() {
        if !fixed(t, d) {
            *r = -(spring(t, d) * get(u, d));
        }
        values([*r])?;
    }
    Ok(())
}

/// Tells you the pull or push in each bar of a truss after you solved it. Use it when you
/// want to know which bars are in tension.
///
/// Returns each bar force `N = E (A/l) (c du + s dv)`, positive in tension.
///
/// # Usage
///
/// Use after [`truss_solve`] to recover axial forces, positive in tension;
/// use [`crate::member_end_forces`] for frame members with bending.
/// Supply a valid [`Truss`] with consistent units: finite coordinates (length), positive
/// finite modulus (force/length²) and area (length²), valid indices, nonnegative finite
/// springs (force/length), finite nodal forces, and no moments or rotational supports.
/// `disp` holds exactly `truss.dofs()` global translations (length), `[ux, uy]` per node;
/// `out` holds exactly one force per bar in bar order. Do not pass local displacements.
/// Use `f64` for the spec's mixed-area truss, whose solve fails the `f32` pivot test.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `nodes`, `bars`, `supports`, or `loads`
/// (see [`Truss::check`]), then incorrect `disp` or `out` lengths.
/// [`Error::NoValue`] for a nonfinite computed bar force, including one caused by
/// nonfinite displacement data. This function does not check structural stability.
///
/// # Examples
///
/// ```
/// use ricemath_frame::{Bar, Truss};
/// use ricemath_frame::bar_forces;
/// let bars = [Bar { start: 0, end: 1, e: 8.0, area: 2.0 }];
/// let t = Truss { nodes: &[[0.0_f64, 0.0], [4.0, 0.0]], bars: &bars,
///                 supports: &[], loads: &[] };
/// let mut out = [0.0];
/// bar_forces(&t, &[0.0, 0.0, 0.5, 0.0], &mut out).unwrap();
/// assert_eq!(out, [2.0]); // Exact binary inputs and result.
/// ```
///
/// # How it fits
///
/// Call it after [`truss_solve`], with the same truss and its `disp`. For
/// frames use [`member_end_forces`](crate::member_end_forces). The method is the [Hooke's
/// law](https://en.wikipedia.org/wiki/Hooke%27s_law).
///
/// # See also
///
/// [`truss_solve`] computes displacements and reactions; [`crate::member_end_forces`]
/// recovers frame forces and moments; [`crate::truss_global_stiffness`] gives a bar matrix.
///
/// # References
/// - Method: `docs/methods/truss.md`, section `bar_forces`.
/// - Kind: derived.
pub fn bar_forces<T: Float>(truss: &Truss<'_, T>, disp: &[T], out: &mut [T]) -> Result<(), Error> {
    truss.check()?;
    if disp.len() != truss.dofs() {
        return Err(invalid("disp", "must hold one value per degree of freedom"));
    }
    if out.len() != truss.bars.len() {
        return Err(invalid("out", "must hold one value per bar"));
    }
    for (b, value) in truss.bars.iter().zip(out) {
        *value = axial(truss, b, disp, T::ZERO)?[2];
    }
    Ok(())
}

fn check_strain<T: Float>(t: &Truss<'_, T>, strain: &[T]) -> Result<(), Error> {
    if strain.len() != t.bars.len() {
        return Err(invalid("strain", "must hold one value per bar"));
    }
    check_finite("strain", strain)
}

/// Solves initial bar strains and fixed support translations with `K_ff d_f = F_f - K_fs d_s`.
/// # Usage
/// Finite `strain` per bar (elongation positive), `prescribed` per dof (only fixed dofs
/// may move). Loads `EA strain` act along each bar. Zero inputs preserve original bits.
/// # Errors
/// As [`truss_solve`]; checks model, strain, prescribed, work, disp, react in order.
/// # Examples
/// ```
/// # use ricemath_frame::{Truss, truss::truss_solve_imposed};
/// # let t = Truss::<f64> { nodes: &[], bars: &[], supports: &[], loads: &[] };
/// truss_solve_imposed(&t, &[], &[], &mut [], &mut [], &mut []).unwrap();
/// ```
/// # See also
/// [`bar_forces_imposed`], [`truss_solve`].
///
/// # References
/// - Method: `docs/methods/truss.md`, section `truss_solve_imposed`.
/// - Kind: derived.
/// - see-also: work `mcguire2000` (docs/pages/bibliography.md), locator missing; read: none.
pub fn truss_solve_imposed<T: Float>(
    truss: &Truss<'_, T>,
    strain: &[T],
    prescribed: &[T],
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(), Error> {
    truss.check()?;
    check_strain(truss, strain)?;
    if prescribed.len() != truss.dofs() {
        return Err(invalid("prescribed", "must hold one value per dof"));
    }
    check_finite("prescribed", prescribed)?;
    for (d, &v) in prescribed.iter().enumerate() {
        if v != T::ZERO && !fixed(truss, d) {
            return Err(invalid("prescribed", "requires fixed components"));
        }
    }
    check_slices(truss.dofs(), work, disp, react)?;
    if strain.iter().chain(prescribed).all(|&v| v == T::ZERO) {
        return truss_solve(truss, work, disp, react);
    }
    solve(truss, strain, prescribed, work, disp, react)
}

/// Returns tension-positive bar forces `EA (elongation / L - strain)`.
/// # Usage
/// As [`bar_forces`]; finite initial `strain` per bar, elongation positive; zero preserves bits.
/// # Errors
/// As [`bar_forces`]; checks model, strain, disp, out in order.
/// # Examples
/// ```
/// use ricemath_frame::{Truss, truss::bar_forces_imposed};
/// let t = Truss::<f64> { nodes: &[], bars: &[], supports: &[], loads: &[] };
/// bar_forces_imposed(&t, &[], &[], &mut []).unwrap();
/// ```
/// # See also
/// [`truss_solve_imposed`], [`bar_forces`].
///
/// # References
/// - Method: `docs/methods/truss.md`, section `bar_forces_imposed`.
/// - Kind: derived.
/// - see-also: work `mcguire2000` (docs/pages/bibliography.md), locator missing; read: none.
pub fn bar_forces_imposed<T: Float>(
    truss: &Truss<'_, T>,
    strain: &[T],
    disp: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    truss.check()?;
    check_strain(truss, strain)?;
    bar_forces(truss, disp, out)?;
    for ((b, &initial), value) in truss.bars.iter().zip(strain).zip(out) {
        if initial != T::ZERO {
            *value = values([*value - b.e * b.area * initial])?[0];
        }
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/truss.rs"]
mod forms;
pub use forms::*;
