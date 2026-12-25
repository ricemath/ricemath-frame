//! Linear elastic analysis of a plane frame: displacements, reactions, member end forces.
//!
//! The specification is in `spec/frame.yaml` and the tests are in `tests/frame.rs`.
//! It uses the module `release`.
//!
//! The model is `crate::model::Frame` (nodes, members with end releases, supports, nodal
//! loads, member loads as local fixed-end forces). A node has the degrees of freedom
//! `ux, uy, rz`: global index `3 * node + j`. Results go into caller slices: `disp` and
//! `react` hold one value per degree of freedom (`n = frame.dofs()`), `work` holds at least
//! `crate::model::work_len(n) = n * (n + 1)` values, and `out` of `member_end_forces` one
//! `[N1, V1, M1, N2, V2, M2]` per member (local axes, forces on the member). The reaction of
//! a fixed component is the force or moment that the support applies to the node; of a
//! spring component `-spring * u`; of a free component 0. A node rotation with no stiffness
//! (every member end at the node released, no rotational support or spring) is a mechanism:
//! `Error::Unstable`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn frame_solve<T: Float>(frame: &Frame<'_, T>, work: &mut [T], disp: &mut [T],
//!     react: &mut [T]) -> Result<(), Error>
//! pub fn member_end_forces<T: Float>(frame: &Frame<'_, T>, disp: &[T], out: &mut [[T; 6]])
//!     -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/frame.yaml` | `frame_solve`, `member_end_forces` | `values.tsv frame_solve`, `member_end_forces` |
//!
//! Input rules (checked first, in this order): `frame.check()` (names `nodes`, `members`,
//! `supports`, `loads`, `member_loads`); then `frame_solve`:
//! `crate::model::check_slices(n, work, disp, react)` (`work`, `disp`, `react`);
//! `member_end_forces`: `disp.len() == n` (`disp`), `out.len() == frame.members.len()`
//! (`out`). A mechanism: `Error::Unstable { dof }` with the global degree of freedom of the
//! failed pivot. A result that is not finite: `Error::NoValue`.
//!
//! Method (keep it: the tolerances of the fixture rows were measured for it with a float
//! mirror, `tools/oracle/mirror.py`, functions `element`, `to_global`, `rotate`, `solve`):
//!
//! ```text
//! T u (local from global) per end: [c*x + s*y, c*y - s*x, rz]; T^T q: [c*x - s*y, s*x + c*y, m]
//! Per member (in order): (c, s, l) = crate::element::direction(start node, end node);
//!   k = crate::release::released_local_stiffness(e, area, inertia, l, release);
//!   fef = the sum (start from 0, in the order of frame.member_loads) of the fef of its
//!         member loads, then crate::release::released_fixed_end(l, fef, release);
//!   kg = crate::element::frame_global_stiffness(...) when release is Neither, else
//!        T^T k T: kt[r][c] = sum over m in order (from 0) of k[r][m] * t[m][c], then
//!        kg[r][c] = sum over m in order (from 0) of t[m][r] * kt[m][c]
//!        (t = the 6x6 block rotation [[c, s, 0], [-s, c, 0], [0, 0, 1]] twice)
//! 1. fixed and spring per dof as in the module truss; free dofs in index order 0..nf.
//! 2. K = work[0 .. nf*nf] (row-major, set to 0), rhs = work[nf*nf .. nf*nf + nf] (set to 0).
//! 3. For each member in order: subtract T^T fef from rhs at its free dofs, then add kg[a][b]
//!    to K for each pair of free dofs (dof list [3s, 3s+1, 3s+2, 3e, 3e+1, 3e+2]).
//! 4. For each load in order: add force[j] to rhs at each free dof of its node.
//! 5. Add spring[d] to the diagonal of K for each free dof d.
//! 6. crate::linalg::ldlt_solve(K, rhs); Unstable { dof: j } becomes Unstable { dof: the
//!    global index of free number j }.
//! 7. disp: the solution at the free dofs, 0 at the fixed dofs.
//! 8. react = 0; for each member in order: q[r] = (sum over m in order, from 0, of
//!    k[r][m] * ul[m]) + fef[r] with ul = T u_e; add T^T q to react at its fixed dofs. Then
//!    for each load in order subtract force[j] at its fixed dofs. Then react[d] =
//!    -(spring[d] * disp[d]) at each free dof.
//! member_end_forces: q of step 8 for each member.
//! ```

use crate::element::{direction, frame_global_geometric_stiffness, frame_global_stiffness};
use crate::error::{Error, invalid, values};
use crate::float::Float;
use crate::model::{Frame, Member, Release, check_slices};
use crate::release::{released_fixed_end, released_local_stiffness};

fn get<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}
fn add<T: Float>(a: &mut [T], i: usize, v: T) {
    if let Some(x) = a.get_mut(i) {
        *x = *x + v;
    }
}
fn restraint<T: Float>(f: &Frame<'_, T>, d: usize) -> (bool, T) {
    let (mut fixed, mut spring) = (false, T::ZERO);
    for s in f.supports.iter().filter(|s| s.node == d / 3) {
        fixed |= s.fix.get(d % 3).copied().unwrap_or(false);
        spring = spring + get(&s.spring, d % 3);
    }
    (fixed, spring)
}
fn free<T: Float>(f: &Frame<'_, T>, d: usize) -> Option<usize> {
    (!restraint(f, d).0).then(|| (0..d).filter(|&i| !restraint(f, i).0).count())
}
fn dofs<T>(m: &Member<T>) -> [usize; 6] {
    let (a, b) = (3 * m.start, 3 * m.end);
    [a, a + 1, a + 2, b, b + 1, b + 2]
}
fn rotate<T: Float>(v: [T; 6], c: T, s: T) -> [T; 6] {
    [
        c * v[0] + s * v[1],
        c * v[1] - s * v[0],
        v[2],
        c * v[3] + s * v[4],
        c * v[4] - s * v[3],
        v[5],
    ]
}
struct Parts<T> {
    c: T,
    s: T,
    k: [[T; 6]; 6],
    fef: [T; 6],
}
fn parts<T: Float>(f: &Frame<'_, T>, i: usize, m: &Member<T>) -> Result<Parts<T>, Error> {
    let a = f.nodes.get(m.start).copied().unwrap_or([T::ZERO; 2]);
    let b = f.nodes.get(m.end).copied().unwrap_or([T::ZERO; 2]);
    let (c, s, l) = direction(a, b)?;
    let k = released_local_stiffness(m.e, m.area, m.inertia, l, m.release)?;
    let mut fef = [T::ZERO; 6];
    for load in f.member_loads.iter().filter(|load| load.member == i) {
        for (v, x) in fef.iter_mut().zip(load.fef) {
            *v = *v + x;
        }
    }
    let fef = released_fixed_end(l, values(fef)?, m.release)?;
    Ok(Parts { c, s, k, fef })
}
fn global<T: Float>(p: &Parts<T>) -> [[T; 6]; 6] {
    let (c, s, z, o) = (p.c, p.s, T::ZERO, T::ONE);
    let t = [
        [c, s, z, z, z, z],
        [-s, c, z, z, z, z],
        [z, z, o, z, z, z],
        [z, z, z, c, s, z],
        [z, z, z, -s, c, z],
        [z, z, z, z, z, o],
    ];
    // Both products accumulate from zero in ascending inner-index order.
    let kt = p.k.map(|row| {
        core::array::from_fn::<_, 6, _>(|j| {
            row.into_iter()
                .zip(t)
                .fold(z, |v, (x, r)| v + x * get(&r, j))
        })
    });
    core::array::from_fn(|i| {
        core::array::from_fn(|j| {
            t.into_iter()
                .zip(kt)
                .fold(z, |v, (r, k)| v + get(&r, i) * get(&k, j))
        })
    })
}
fn forces<T: Float>(p: &Parts<T>, ds: [usize; 6], u: &[T]) -> Result<[T; 6], Error> {
    let ul = rotate(ds.map(|d| get(u, d)), p.c, p.s);
    let mut q = p.fef;
    for ((v, row), fef) in q.iter_mut().zip(p.k).zip(p.fef) {
        let sum = row.iter().zip(ul).fold(T::ZERO, |sum, (x, y)| sum + *x * y);
        *v = sum + fef;
    }
    values(q)
}

/// Tells you how a whole frame moves under its loads, and what force and moment each support
/// gives. Use it for any frame of beams, with or without hinges.
///
/// Solves `K u = P - sum(T^T fef)` and recovers support reactions.
/// Checks `frame.check()`, then the lengths of `work`, `disp`, and `react` in order.
///
/// # Usage
///
/// Use for members that bend; use `truss_solve` for pinned bars only.
/// Give one consistent unit set (kN, m); `work` holds `work_len(n)` values, `disp` and
/// `react` hold `n = frame.dofs()`. Member loads are local fixed-end forces (`fef_*`).
/// Use `f64` for slender or ill-conditioned frames: `f32` keeps fewer digits.
/// Too few supports is a common mistake: it gives `Unstable`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a model that fails [`Frame::check`], or a wrong length of
/// `work`, `disp` or `react`. [`Error::Unstable`] for a mechanism (`dof` is global).
/// [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame_solve};
/// // Cantilever, l = 4 m, 10 kN down at the tip, EI = 16000 kN m^2.
/// let m = Member { start: 0, end: 1, e: 2.0e8_f64, area: 0.004, inertia: 8.0e-5,
///     release: Release::Neither };
/// let frame = Frame {
///     nodes: &[[0.0, 0.0], [4.0, 0.0]],
///     members: &[m],
///     supports: &[Support { node: 0, fix: [true; 3], spring: [0.0; 3] }],
///     loads: &[NodalLoad { node: 1, force: [0.0, -10.0, 0.0] }],
///     member_loads: &[],
/// };
/// let (mut work, mut disp, mut react) = ([0.0; 42], [0.0; 6], [0.0; 6]);
/// frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
/// assert!((disp[4] + 640.0 / 48_000.0).abs() < 1e-12); // -P l^3 / (3 EI)
/// assert!((react[1] - 10.0).abs() < 1e-9 && (react[2] - 40.0).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// Check the model with [`Frame::check`], size the lists with
/// [`Frame::dofs`] and [`work_len`](crate::work_len), and make member loads
/// with the `fef_` functions. After the solve call
/// [`member_end_forces`]. For pinned bars only, use
/// [`truss_solve`](crate::truss_solve). The method is the [direct stiffness
/// method](https://en.wikipedia.org/wiki/Direct_stiffness_method).
///
/// # See also
///
/// - [`member_end_forces`]: member forces from `disp`.
/// - [`truss_solve`](crate::truss_solve): pinned bars, 2 dofs per node.
/// - [`ldlt_solve`](crate::linalg::ldlt_solve): the solver for your own system.
///
/// # References
/// - Method: docs/methods/frame.md, section frame_solve.
/// - Kind: derived.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn frame_solve<T: Float>(
    frame: &Frame<'_, T>,
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(), Error> {
    frame.check()?;
    check_slices(frame.dofs(), work, disp, react)?;
    solve(frame, &[], &[], work, disp, react).map(|_| ())
}

fn solve<T: Float>(
    frame: &Frame<'_, T>,
    axial: &[T],
    prescribed: &[T],
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(T, T), Error> {
    let n = frame.dofs();
    let nf = (0..n).filter(|&d| !restraint(frame, d).0).count();
    let (matrix, rest) = work.split_at_mut(nf * nf);
    let (rhs, _) = rest.split_at_mut(nf);
    matrix.fill(T::ZERO);
    rhs.fill(T::ZERO);
    for (i, m) in frame.members.iter().enumerate() {
        let p = parts(frame, i, m)?;
        let mut kg = if m.release == Release::Neither {
            frame_global_stiffness(
                m.e,
                m.area,
                m.inertia,
                frame.nodes.get(m.start).copied().unwrap_or([T::ZERO; 2]),
                frame.nodes.get(m.end).copied().unwrap_or([T::ZERO; 2]),
            )?
        } else {
            global(&p)
        };
        if get(axial, i) != T::ZERO {
            for (row, g) in kg.iter_mut().zip(frame_global_geometric_stiffness(
                get(axial, i),
                frame.nodes.get(m.start).copied().unwrap_or([T::ZERO; 2]),
                frame.nodes.get(m.end).copied().unwrap_or([T::ZERO; 2]),
            )?) {
                for (x, y) in row.iter_mut().zip(g) {
                    *x = *x + y;
                }
            }
        }
        let fg = rotate(p.fef, p.c, -p.s);
        let ds = dofs(m);
        for ((d, v), row) in ds.iter().zip(fg).zip(kg) {
            if let Some(a) = free(frame, *d) {
                add(rhs, a, -v);
                for (d, x) in ds.iter().zip(row) {
                    if let Some(b) = free(frame, *d) {
                        add(matrix, a * nf + b, x);
                    } else if get(prescribed, *d) != T::ZERO {
                        add(rhs, a, -(x * get(prescribed, *d)));
                    }
                }
            }
        }
    }
    for load in frame.loads {
        for (j, v) in load.force.iter().enumerate() {
            if let Some(a) = free(frame, 3 * load.node + j) {
                add(rhs, a, *v);
            }
        }
    }
    for d in 0..n {
        if let Some(a) = free(frame, d) {
            add(matrix, a * nf + a, restraint(frame, d).1);
        }
    }
    crate::linalg::ldlt_solve(matrix, rhs).map_err(|e| match e {
        Error::Unstable { dof } => Error::Unstable {
            dof: (0..n)
                .filter(|&d| !restraint(frame, d).0)
                .nth(dof)
                .unwrap_or(n),
        },
        other => other,
    })?;
    let (mut change, mut norm) = (T::ZERO, T::ZERO);
    for (d, u) in disp.iter_mut().enumerate() {
        let next = free(frame, d).map_or(get(prescribed, d), |a| get(rhs, a));
        if (next - *u).abs() > change {
            change = (next - *u).abs();
        }
        if next.abs() > norm {
            norm = next.abs();
        }
        *u = next;
        values([*u])?;
    }
    reactions(frame, axial, disp, react)?;
    Ok((change, norm))
}

fn reactions<T: Float>(
    frame: &Frame<'_, T>,
    axial: &[T],
    disp: &[T],
    react: &mut [T],
) -> Result<(), Error> {
    react.fill(T::ZERO);
    for (i, m) in frame.members.iter().enumerate() {
        let p = parts(frame, i, m)?;
        let ds = dofs(m);
        let mut q = rotate(forces(&p, ds, disp)?, p.c, -p.s);
        if get(axial, i) != T::ZERO {
            for (v, row) in q.iter_mut().zip(frame_global_geometric_stiffness(
                get(axial, i),
                frame.nodes.get(m.start).copied().unwrap_or([T::ZERO; 2]),
                frame.nodes.get(m.end).copied().unwrap_or([T::ZERO; 2]),
            )?) {
                *v = *v
                    + row
                        .iter()
                        .zip(ds)
                        .fold(T::ZERO, |sum, (k, d)| sum + *k * get(disp, d));
            }
        }
        for (d, v) in ds.iter().zip(q) {
            if restraint(frame, *d).0 {
                add(react, *d, v);
            }
        }
    }
    for load in frame.loads {
        for (j, v) in load.force.iter().enumerate() {
            let d = 3 * load.node + j;
            if restraint(frame, d).0 {
                add(react, d, -*v);
            }
        }
    }
    for (d, r) in react.iter_mut().enumerate() {
        if !restraint(frame, d).0 {
            *r = -(restraint(frame, d).1 * get(disp, d));
        }
        values([*r])?;
    }
    Ok(())
}

/// Tells you the forces at both ends of each member after you solved a frame. Use it to see
/// what each beam carries.
///
/// Recovers local forces on each member, `q = k T u + fef`.
/// Checks `frame.check()`, then `disp.len() == frame.dofs()` and one `out` per member.
///
/// # Usage
///
/// Use after `frame_solve` for `[N1, V1, M1, N2, V2, M2]` per member in local axes;
/// use `section_forces` for a station inside a member, `bar_forces` for a truss.
/// Give the same `frame` and its `disp` (`frame.dofs()` values); `out` holds one entry
/// per member. The values act on the member: `N1 > 0` is compression at the start.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a model that fails [`Frame::check`], or a wrong length of
/// `disp` or `out`. [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame_solve, member_end_forces};
/// // Cantilever, l = 4 m, 10 kN down at the tip, EI = 16000 kN m^2.
/// let m = Member { start: 0, end: 1, e: 2.0e8_f64, area: 0.004, inertia: 8.0e-5,
///     release: Release::Neither };
/// let frame = Frame {
///     nodes: &[[0.0, 0.0], [4.0, 0.0]],
///     members: &[m],
///     supports: &[Support { node: 0, fix: [true; 3], spring: [0.0; 3] }],
///     loads: &[NodalLoad { node: 1, force: [0.0, -10.0, 0.0] }],
///     member_loads: &[],
/// };
/// let (mut work, mut disp, mut react) = ([0.0; 42], [0.0; 6], [0.0; 6]);
/// frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
/// let mut out = [[0.0; 6]];
/// member_end_forces(&frame, &disp, &mut out).unwrap();
/// assert!((out[0][1] - 10.0).abs() < 1e-9 && (out[0][2] - 40.0).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// Call it after [`frame_solve`], with the same frame. Then use the six
/// numbers as `q` in [`section_forces`](crate::section_forces) to look inside the member. For a
/// truss use [`bar_forces`](crate::bar_forces). The method is the [stiffness
/// matrix](https://en.wikipedia.org/wiki/Stiffness_matrix).
///
/// # See also
///
/// - [`frame_solve`]: gives `disp`.
/// - [`section_forces`](crate::section_forces): forces at a station.
/// - [`bar_forces`](crate::bar_forces): the truss counterpart.
///
/// # References
/// - Method: docs/methods/frame.md, section member_end_forces.
/// - Kind: derived.
pub fn member_end_forces<T: Float>(
    frame: &Frame<'_, T>,
    disp: &[T],
    out: &mut [[T; 6]],
) -> Result<(), Error> {
    frame.check()?;
    if disp.len() != frame.dofs() {
        return Err(invalid("disp", "must hold one value per degree of freedom"));
    }
    if out.len() != frame.members.len() {
        return Err(invalid("out", "must hold one vector per member"));
    }
    for (i, (m, q)) in frame.members.iter().zip(out).enumerate() {
        *q = forces(&parts(frame, i, m)?, dofs(m), disp)?;
    }
    Ok(())
}

/// Solves with the released elastic stiffness plus consistent geometric stiffness.
/// # Usage
/// Give one finite tension-positive axial force per member; buffers as [`frame_solve`]. Zero axial reproduces it bit for bit; releases affect only elastic stiffness.
/// # Errors
/// Checks model, axial, then buffers: [`Error::InvalidInput`]; nonpositive pivot: [`Error::Unstable`]; nonfinite result: [`Error::NoValue`].
/// # Examples
/// For the [`frame_solve`] example: `frame_solve_with_axial(&frame, &[0.0], &mut work, &mut disp, &mut react)?`.
/// # See also
/// [`frame_solve_p_delta`] updates axial forces iteratively.
///
/// # References
/// - Method: docs/methods/frame.md, section frame_solve_with_axial.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn frame_solve_with_axial<T: Float>(
    frame: &Frame<'_, T>,
    axial: &[T],
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(), Error> {
    frame.check()?;
    if axial.len() != frame.members.len() {
        return Err(invalid("axial", "must hold one finite value per member"));
    }
    crate::error::check_finite("axial", axial)?;
    check_slices(frame.dofs(), work, disp, react)?;
    solve(frame, axial, &[], work, disp, react).map(|_| ())
}
/// Iterates from zero axial force, updating tension-positive axial as `(N2-N1)/2` from elastic end forces.
/// Returns the solve count when `max(abs(d_new-d_old)) <= tol * max(abs(d_new))`.
/// # Usage
/// Give `max_iter >= 1`, finite `tol > 0`, one finite axial value per member; buffers as [`frame_solve`].
/// Axial and displacement start at zero. Zero load converges in one solve; errors may leave partial outputs.
/// # Errors
/// Checks model, `max_iter`, `tol`, `axial`, buffers: [`Error::InvalidInput`]; nonpositive pivot: [`Error::Unstable`]; overflow or no convergence: [`Error::NoValue`].
/// # Examples
/// For the [`frame_solve`] example: `frame_solve_p_delta(&frame, 50, 1e-5, &mut [0.0], &mut work, &mut disp, &mut react)?`.
/// # See also
/// [`frame_solve_with_axial`] solves for prescribed axial forces.
///
/// # References
/// - Method: docs/methods/frame.md, section frame_solve_p_delta.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn frame_solve_p_delta<T: Float>(
    frame: &Frame<'_, T>,
    max_iter: usize,
    tol: T,
    axial: &mut [T],
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<usize, Error> {
    frame.check()?;
    if max_iter == 0 {
        return Err(invalid("max_iter", "must be at least one"));
    }
    crate::error::check_positive("tol", tol)?;
    if axial.len() != frame.members.len() {
        return Err(invalid("axial", "must hold one finite value per member"));
    }
    crate::error::check_finite("axial", axial)?;
    check_slices(frame.dofs(), work, disp, react)?;
    axial.fill(T::ZERO);
    disp.fill(T::ZERO);
    for iteration in 1..=max_iter {
        let (change, norm) = solve(frame, axial, &[], work, disp, react)?;
        for (i, (m, a)) in frame.members.iter().zip(axial.iter_mut()).enumerate() {
            let q = forces(&parts(frame, i, m)?, dofs(m), disp)?;
            *a = q[3] * T::HALF - q[0] * T::HALF;
            values([*a])?;
        }
        if change / tol <= norm {
            return Ok(iteration);
        }
    }
    Err(Error::NoValue {
        reason: "P-Delta iteration did not converge",
    })
}

/// Solves a frame with prescribed translations and rotations at fixed components.
/// # Usage
/// Give one finite value per dof, nonzero only where a support fixes that component.
/// Springs alone are free components. Buffers have the same lengths as [`frame_solve`].
/// Zero prescriptions reproduce [`frame_solve`] bit for bit.
/// # Errors
/// Checks the model, prescribed length, finite values, fixed components, then buffers.
/// Invalid inputs give [`Error::InvalidInput`], mechanisms [`Error::Unstable`], and
/// nonfinite results [`Error::NoValue`]. Errors may leave partial outputs.
/// # Examples
/// ```
/// use ricemath_frame::{Frame, frame::frame_solve_prescribed};
/// let f = Frame::<f64> { nodes: &[], members: &[], supports: &[],
///     loads: &[], member_loads: &[] };
/// frame_solve_prescribed(&f, &[], &mut [], &mut [], &mut []).unwrap();
/// ```
/// # See also
/// [`frame_solve`], [`member_end_forces`] for settlement forces from the displacement.
///
/// # References
/// - Method: docs/methods/frame.md, section frame_solve_prescribed.
/// - Kind: textbook.
/// - see-also: McGuire, William, Gallagher, Richard H., Ziemian, Ronald D., Matrix Structural Analysis, locator missing; read: none.
pub fn frame_solve_prescribed<T: Float>(
    frame: &Frame<'_, T>,
    prescribed: &[T],
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(), Error> {
    frame.check()?;
    if prescribed.len() != frame.dofs() {
        return Err(invalid("prescribed", "must hold one value per dof"));
    }
    crate::error::check_finite("prescribed", prescribed)?;
    for (d, &v) in prescribed.iter().enumerate() {
        if v != T::ZERO && !restraint(frame, d).0 {
            return Err(invalid("prescribed", "requires fixed components"));
        }
    }
    check_slices(frame.dofs(), work, disp, react)?;
    if prescribed.iter().all(|&v| v == T::ZERO) {
        return frame_solve(frame, work, disp, react);
    }
    solve(frame, &[], prescribed, work, disp, react).map(|_| ())
}
