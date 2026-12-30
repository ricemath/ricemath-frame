//! The model types of a plane truss and a plane frame, and their input checks.
//!
//! Design points G4 to G6 (`PLAN.md`). Global axes: `X` to the right, `Y` up, rotations and
//! moments counterclockwise positive. A node has the degrees of freedom `ux, uy` (truss) or
//! `ux, uy, rz` (frame); the global degree of freedom of component `j` of node `n` is
//! `dofs_per_node * n + j`. The local axis `x` of an element points from its start node to
//! its end node; the local axis `y` is `x` turned by +90 degrees.
//!
//! The model is caller data in caller slices: the crate allocates nothing. The checks
//! [`Truss::check`], [`Frame::check`] and [`check_slices`] run in the order of the fields.

use crate::error::{Error, check_finite, check_positive, invalid};
use crate::float::Float;

/// A bar of a truss: an axial member with pinned ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar<T> {
    /// The index of the start node.
    pub start: usize,
    /// The index of the end node.
    pub end: usize,
    /// The modulus of elasticity `E`.
    pub e: T,
    /// The cross-section area `A`.
    pub area: T,
}

/// The moment releases (hinges) at the ends of a frame member.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Release {
    /// No release: both ends are rigid.
    #[default]
    Neither,
    /// The moment at the start end is 0 (a hinge at the start).
    Start,
    /// The moment at the end end is 0 (a hinge at the end).
    End,
    /// The moments at both ends are 0 (the member carries axial force and transverse load
    /// only).
    Both,
}

/// A member of a frame: an Euler-Bernoulli beam-column element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member<T> {
    /// The index of the start node.
    pub start: usize,
    /// The index of the end node.
    pub end: usize,
    /// The modulus of elasticity `E`.
    pub e: T,
    /// The cross-section area `A`.
    pub area: T,
    /// The second moment of area `I` about the axis normal to the plane.
    pub inertia: T,
    /// The moment releases at the ends.
    pub release: Release,
}

/// A support of a node: fixed components and elastic springs.
///
/// Component order `[x, y, rotation]`. A truss uses the components `x` and `y` only: its
/// rotation component must be not fixed and have a spring of 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Support<T> {
    /// The index of the node.
    pub node: usize,
    /// The fixed components (the displacement is 0).
    pub fix: [bool; 3],
    /// The spring stiffness of each component (0 for no spring). A component cannot be both
    /// fixed and on a spring.
    pub spring: [T; 3],
}

/// A load on a node in global axes: `[Fx, Fy, Mz]`. A truss load has `Mz = 0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodalLoad<T> {
    /// The index of the node.
    pub node: usize,
    /// The force components and the moment.
    pub force: [T; 3],
}

/// A load on a member, given by its fixed-end forces in local axes.
///
/// `fef = [N1, V1, M1, N2, V2, M2]`: the forces and moments that the two fixed ends apply to
/// the member when its end displacements are 0 (the functions of the modules `fixed_end`,
/// `varying` and `thermal` give them). Several loads on one member add.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MemberLoad<T> {
    /// The index of the member.
    pub member: usize,
    /// The fixed-end forces in local axes, for a member without releases.
    pub fef: [T; 6],
}

/// A plane truss: nodes, bars, supports and nodal loads.
#[derive(Clone, Copy, Debug)]
pub struct Truss<'a, T> {
    /// The node coordinates `[x, y]`.
    pub nodes: &'a [[T; 2]],
    /// The bars.
    pub bars: &'a [Bar<T>],
    /// The supports.
    pub supports: &'a [Support<T>],
    /// The nodal loads.
    pub loads: &'a [NodalLoad<T>],
}

/// A plane frame: nodes, members, supports, nodal loads and member loads.
#[derive(Clone, Copy, Debug)]
pub struct Frame<'a, T> {
    /// The node coordinates `[x, y]`.
    pub nodes: &'a [[T; 2]],
    /// The members.
    pub members: &'a [Member<T>],
    /// The supports.
    pub supports: &'a [Support<T>],
    /// The nodal loads.
    pub loads: &'a [NodalLoad<T>],
    /// The member loads.
    pub member_loads: &'a [MemberLoad<T>],
}

/// Tells you how much work space the solvers need. You give the number of degrees of freedom,
/// and you get the size of the work list to prepare.
///
/// The length of the work slice of a structure with `n` degrees of freedom in all:
/// `n * (n + 1)`.
///
/// # Usage
///
/// Use the model's degree-of-freedom count to size the solver work slice.
/// Choose `n` so that `n * (n + 1)` fits in `usize`; a larger `n` gives `usize::MAX`, which no slice holds.
///
/// # Examples
///
/// ```
/// use ricemath_frame::work_len;
/// assert_eq!(work_len(6), 42);
/// ```
///
/// # How it fits
///
/// Call it after [`Truss::dofs`] or [`Frame::dofs`] and
/// before [`truss_solve`](crate::truss_solve) or [`frame_solve`](crate::frame_solve).
///
/// # See also
///
/// - [`Truss::dofs`]: the truss degree-of-freedom count.
/// - [`Frame::dofs`]: the frame degree-of-freedom count.
///
/// # References
/// - Method: `docs/methods/model.md`, section `work_len`.
/// - Kind: definition.
#[must_use]
pub const fn work_len(n: usize) -> usize {
    n.saturating_mul(n.saturating_add(1))
}

/// Checks the node coordinates.
fn check_nodes<T: Float>(nodes: &[[T; 2]]) -> Result<(), Error> {
    if nodes.iter().all(|p| p.iter().all(|v| v.is_finite())) {
        Ok(())
    } else {
        Err(invalid("nodes", "every coordinate must be finite"))
    }
}

/// Checks the node indices of an element and that its ends do not coincide.
fn check_ends<T: Float>(
    name: &'static str,
    nodes: &[[T; 2]],
    start: usize,
    end: usize,
) -> Result<(), Error> {
    match (nodes.get(start), nodes.get(end)) {
        (Some(_), Some(_)) if start != end => Ok(()),
        _ => Err(invalid(
            name,
            "a node index is out of range, or start equals end",
        )),
    }
}

/// Checks that the two end nodes of an element are not at one point.
fn check_length<T: Float>(
    name: &'static str,
    nodes: &[[T; 2]],
    start: usize,
    end: usize,
) -> Result<(), Error> {
    match (nodes.get(start), nodes.get(end)) {
        (Some(a), Some(b)) if a.iter().zip(b).any(|(x, y)| x != y) => Ok(()),
        _ => Err(invalid(name, "the two end nodes are at one point")),
    }
}

/// Re-maps the error of a value check to the name of the slice.
fn named(name: &'static str, r: Result<(), Error>) -> Result<(), Error> {
    r.map_err(|_| invalid(name, "a value must be finite and greater than 0"))
}

/// Checks the supports of a structure with `dofs` components per node (2 or 3).
fn check_supports<T: Float>(
    supports: &[Support<T>],
    n_nodes: usize,
    dofs: usize,
) -> Result<(), Error> {
    for s in supports {
        if s.node >= n_nodes {
            return Err(invalid("supports", "a node index is out of range"));
        }
        let ok = s
            .fix
            .iter()
            .zip(&s.spring)
            .enumerate()
            .all(|(j, (&fixed, &k))| {
                k.is_finite()
                    && k >= T::ZERO
                    && !(fixed && k > T::ZERO)
                    && (j < dofs || (!fixed && k <= T::ZERO))
            });
        if !ok {
            return Err(invalid(
                "supports",
                "a spring must be finite and at least 0, not on a fixed component, and a truss \
                 support has no rotation component",
            ));
        }
    }
    Ok(())
}

/// Checks the nodal loads of a structure with `dofs` components per node (2 or 3).
fn check_loads<T: Float>(loads: &[NodalLoad<T>], n_nodes: usize, dofs: usize) -> Result<(), Error> {
    for l in loads {
        let ok = l.node < n_nodes
            && l.force.iter().all(|v| v.is_finite())
            && (dofs == 3 || l.force.get(2).is_some_and(|&m| m == T::ZERO));
        if !ok {
            return Err(invalid(
                "loads",
                "a node index is out of range, a value is not finite, or a truss load has a moment",
            ));
        }
    }
    Ok(())
}

impl<T: Float> Truss<'_, T> {
    /// Tells you how many ways the nodes of a truss can move. You need this number to size the
    /// lists for `truss_solve`.
    ///
    /// The number of degrees of freedom: `2 * nodes.len()`.
    ///
    /// # Usage
    ///
    /// Use to size `disp` and `react` of `truss_solve`; use `work_len` for `work`.
    /// A truss node has `ux, uy` (the result is a count); a frame node has three.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_frame::{Bar, Truss};
    /// let bar = Bar { start: 0, end: 1, e: 2.0e8_f64, area: 0.001 };
    /// let nodes = [[0.0, 0.0], [3.0, 4.0]];
    /// let truss = Truss { nodes: &nodes, bars: &[bar], supports: &[], loads: &[] };
    /// assert_eq!(truss.dofs(), 4);
    /// ```
    ///
    /// # How it fits
    ///
    /// Use the result to size `disp` and `react` for [`truss_solve`](crate::truss_solve), and give
    /// it to [`work_len`] to size `work`.
    ///
    /// # See also
    ///
    /// - [`work_len`]: length of `work` for this count.
    /// - [`Frame::dofs`](crate::Frame::dofs): three per node.
    ///
    /// # References
    /// - Method: `docs/methods/model.md`, section `trussdofs`.
    /// - Kind: definition.
    #[must_use]
    pub fn dofs(&self) -> usize {
        2 * self.nodes.len()
    }

    /// Checks that a truss description is complete and makes sense. Use it before you trust the
    /// data of a model.
    ///
    /// Checks the input rules of the truss, in this order: nodes (finite); each bar (node
    /// indices in range and different, `e` and `area` finite and greater than 0, the ends not
    /// at one point); supports (node index, springs finite and at least 0, no spring on a
    /// fixed component, no rotation component); loads (node index, finite, no moment).
    ///
    /// # Usage
    ///
    /// Use to validate input early; `truss_solve` and `bar_forces` call it themselves.
    /// Use one consistent unit set; `e`, `area` are positive, springs at least 0.
    /// It does not find a mechanism: only the solve does.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: `nodes` (nonfinite coordinate); `bars` (bad index, `e` or `area`,
    /// coincident ends); `supports` (bad index or spring, spring on a fixed component, rotation);
    /// `loads` (bad index, nonfinite value, moment).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_frame::{Bar, Truss};
    /// let bar = Bar { start: 0, end: 1, e: 2.0e8_f64, area: 0.001 };
    /// let nodes = [[0.0, 0.0], [3.0, 4.0]];
    /// let truss = Truss { nodes: &nodes, bars: &[bar], supports: &[], loads: &[] };
    /// assert!(truss.check().is_ok());
    /// ```
    ///
    /// # How it fits
    ///
    /// [`truss_solve`](crate::truss_solve) and [`bar_forces`](crate::bar_forces) call this check
    /// themselves, so call it on its own only to find a fault early. The matching check for beams
    /// is [`Frame::check`].
    ///
    /// # See also
    ///
    /// - [`Frame::check`](crate::Frame::check): the frame rules.
    /// - [`truss_solve`](crate::truss_solve): also finds mechanisms.
    ///
    /// # References
    /// - Method: `docs/methods/model.md`, section `trusscheck`.
    /// - Kind: definition.
    pub fn check(&self) -> Result<(), Error> {
        check_nodes(self.nodes)?;
        for b in self.bars {
            check_ends("bars", self.nodes, b.start, b.end)?;
            named("bars", check_positive("e", b.e))?;
            named("bars", check_positive("area", b.area))?;
            check_length("bars", self.nodes, b.start, b.end)?;
        }
        check_supports(self.supports, self.nodes.len(), 2)?;
        check_loads(self.loads, self.nodes.len(), 2)
    }
}

impl<T: Float> Frame<'_, T> {
    /// Tells you how many ways the nodes of a frame can move. You need this number to size the
    /// lists for `frame_solve`.
    ///
    /// The number of degrees of freedom: `3 * nodes.len()`.
    ///
    /// # Usage
    ///
    /// Use to size `disp` and `react` of `frame_solve`; use `work_len` for `work`.
    /// A frame node has `ux, uy, rz` (the result is a count); a truss node has two.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_frame::{Frame, Member, Release};
    /// let m = Member { start: 0, end: 1, e: 2.0e8_f64, area: 0.004, inertia: 8.0e-5,
    ///     release: Release::Neither };
    /// let nodes = [[0.0, 0.0], [4.0, 0.0]];
    /// let frame = Frame { nodes: &nodes, members: &[m], supports: &[], loads: &[], member_loads: &[] };
    /// assert_eq!(frame.dofs(), 6);
    /// ```
    ///
    /// # How it fits
    ///
    /// Use the result to size `disp` and `react` for [`frame_solve`](crate::frame_solve), and give
    /// it to [`work_len`] to size `work`.
    ///
    /// # See also
    ///
    /// - [`work_len`]: length of `work` for this count.
    /// - [`Truss::dofs`](crate::Truss::dofs): two per node.
    ///
    /// # References
    /// - Method: `docs/methods/model.md`, section `framedofs`.
    /// - Kind: definition.
    #[must_use]
    pub fn dofs(&self) -> usize {
        3 * self.nodes.len()
    }

    /// Checks that a frame description is complete and makes sense. Use it before you trust the
    /// data of a model.
    ///
    /// Checks the input rules of the frame, in this order: nodes (finite); each member (node
    /// indices in range and different, `e`, `area` and `inertia` finite and greater than 0,
    /// the ends not at one point); supports (node index, springs finite and at least 0, no
    /// spring on a fixed component); loads (node index, finite); member loads (member index
    /// in range, finite).
    ///
    /// # Usage
    ///
    /// Use to validate input early; `frame_solve` and `member_end_forces` call it themselves.
    /// Use one consistent unit set; `e`, `area`, `inertia` are positive, springs at least 0.
    /// It does not find a mechanism: only the solve does.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: `nodes` (nonfinite coordinate); `members` (bad index, `e`, `area` or
    /// `inertia`, coincident ends); `supports` (bad index or spring, spring on a fixed component);
    /// `loads` (bad index, nonfinite value); `member_loads` (bad index, nonfinite `fef`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_frame::{Frame, Member, Release};
    /// let m = Member { start: 0, end: 1, e: 2.0e8_f64, area: 0.004, inertia: 8.0e-5,
    ///     release: Release::Neither };
    /// let nodes = [[0.0, 0.0], [4.0, 0.0]];
    /// let frame = Frame { nodes: &nodes, members: &[m], supports: &[], loads: &[], member_loads: &[] };
    /// assert!(frame.check().is_ok());
    /// ```
    ///
    /// # How it fits
    ///
    /// [`frame_solve`](crate::frame_solve) and [`member_end_forces`](crate::member_end_forces) call
    /// this check themselves. The matching check for pinned bars is
    /// [`Truss::check`].
    ///
    /// # See also
    ///
    /// - [`Truss::check`](crate::Truss::check): the truss rules.
    /// - [`frame_solve`](crate::frame_solve): also finds mechanisms.
    ///
    /// # References
    /// - Method: `docs/methods/model.md`, section `framecheck`.
    /// - Kind: definition.
    pub fn check(&self) -> Result<(), Error> {
        check_nodes(self.nodes)?;
        for m in self.members {
            check_ends("members", self.nodes, m.start, m.end)?;
            named("members", check_positive("e", m.e))?;
            named("members", check_positive("area", m.area))?;
            named("members", check_positive("inertia", m.inertia))?;
            check_length("members", self.nodes, m.start, m.end)?;
        }
        check_supports(self.supports, self.nodes.len(), 3)?;
        check_loads(self.loads, self.nodes.len(), 3)?;
        for l in self.member_loads {
            if l.member >= self.members.len() {
                return Err(invalid("member_loads", "a member index is out of range"));
            }
            check_finite("member_loads", &l.fef)?;
        }
        Ok(())
    }
}

/// Checks the lengths of the slices of a solve of a structure with `n` degrees of freedom:
/// `work.len() >= work_len(n)`, `disp.len() == n`, `react.len() == n`.
///
/// # Usage
///
/// Use to check output slices before your own solve; the crate solvers call it.
/// `n` is the count of degrees of freedom (`dofs()`), not of nodes. `work` may be longer
/// than `work_len(n)`; `disp` and `react` must have exactly `n` values.
///
/// # Errors
///
/// [`Error::InvalidInput`] `work` (shorter than `work_len(n)`), `disp` or `react`
/// (length not `n`).
///
/// # Examples
///
/// ```
/// use ricemath_frame::model::check_slices;
/// let (work, disp, react) = ([0.0_f64; 42], [0.0; 6], [0.0; 6]);
/// assert!(check_slices(6, &work, &disp, &react).is_ok());
/// ```
///
/// # See also
///
/// - [`work_len`]: the needed length of `work`.
/// - [`Frame::dofs`](crate::Frame::dofs): gives `n` for a frame.
/// - [`Truss::dofs`](crate::Truss::dofs): gives `n` for a truss.
///
/// # References
/// - Method: `docs/methods/model.md`, section `check_slices`.
/// - Kind: definition.
pub fn check_slices<T>(n: usize, work: &[T], disp: &[T], react: &[T]) -> Result<(), Error> {
    if work.len() < work_len(n) {
        return Err(invalid("work", "must hold at least n * (n + 1) values"));
    }
    if disp.len() != n {
        return Err(invalid("disp", "must hold one value per degree of freedom"));
    }
    if react.len() != n {
        return Err(invalid(
            "react",
            "must hold one value per degree of freedom",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        Bar, Frame, Member, MemberLoad, NodalLoad, Release, Support, Truss, check_slices, work_len,
    };
    use crate::error::Error;

    const NODES: [[f64; 2]; 3] = [[0.0, 0.0], [4.0, 0.0], [2.0, 3.0]];

    fn bar(start: usize, end: usize, area: f64) -> Bar<f64> {
        Bar {
            start,
            end,
            e: 2e8,
            area,
        }
    }

    fn pin(node: usize) -> Support<f64> {
        Support {
            node,
            fix: [true, true, false],
            spring: [0.0; 3],
        }
    }

    fn name(r: Result<(), Error>) -> &'static str {
        match r {
            Err(Error::InvalidInput { name, .. }) => name,
            Ok(()) => "ok",
            Err(_) => "other",
        }
    }

    fn truss_name(
        bars: &[Bar<f64>],
        supports: &[Support<f64>],
        loads: &[NodalLoad<f64>],
    ) -> &'static str {
        name(
            Truss {
                nodes: &NODES,
                bars,
                supports,
                loads,
            }
            .check(),
        )
    }

    #[test]
    fn endpoint_check_rejects_equal_and_missing_indices() {
        // Given valid coordinates, when either index is absent or both indices are
        // equal, then the endpoint check itself rejects them before later checks.
        for (start, end) in [(0, 0), (0, 3), (3, 0)] {
            assert_eq!(
                super::check_ends("bars", &NODES, start, end),
                Err(Error::InvalidInput {
                    name: "bars",
                    reason: "a node index is out of range, or start equals end",
                })
            );
        }
        assert_eq!(super::check_ends("bars", &NODES, 0, 1), Ok(()));
    }

    #[test]
    fn truss_checks() {
        let bars = [bar(0, 1, 1e-3), bar(1, 2, 1e-3)];
        let load = [NodalLoad {
            node: 2,
            force: [1.0, -2.0, 0.0],
        }];
        assert_eq!(truss_name(&bars, &[pin(0)], &load), "ok");
        assert_eq!(truss_name(&[bar(0, 3, 1e-3)], &[], &[]), "bars");
        assert_eq!(truss_name(&[bar(1, 1, 1e-3)], &[], &[]), "bars");
        assert_eq!(truss_name(&[bar(0, 1, -1.0)], &[], &[]), "bars");
        assert_eq!(truss_name(&bars, &[pin(3)], &[]), "supports");
        let mut s = pin(0);
        s.fix[2] = true;
        assert_eq!(truss_name(&bars, &[s], &[]), "supports");
        s = pin(0);
        s.spring[0] = 5.0;
        assert_eq!(truss_name(&bars, &[s], &[]), "supports");
        s = pin(0);
        s.fix = [false; 3];
        s.spring = [1.0, -1.0, 0.0];
        assert_eq!(truss_name(&bars, &[s], &[]), "supports");
        let moment = [NodalLoad {
            node: 2,
            force: [0.0, 0.0, 1.0],
        }];
        assert_eq!(truss_name(&bars, &[], &moment), "loads");
        let far = [NodalLoad {
            node: 9,
            force: [0.0; 3],
        }];
        assert_eq!(truss_name(&bars, &[], &far), "loads");
        let nodes = [[0.0, 0.0], [0.0, 0.0]];
        let t = Truss {
            nodes: &nodes,
            bars: &[bar(0, 1, 1.0)],
            supports: &[],
            loads: &[],
        };
        assert_eq!(name(t.check()), "bars");
        let nan = [[0.0, f64::NAN]];
        let t = Truss {
            nodes: &nan,
            bars: &[],
            supports: &[],
            loads: &[],
        };
        assert_eq!(name(t.check()), "nodes");
    }

    #[test]
    fn frame_checks() {
        let m = Member {
            start: 0,
            end: 1,
            e: 2e8_f32,
            area: 4e-3,
            inertia: 8e-5,
            release: Release::default(),
        };
        let nodes = [[0.0_f32, 0.0], [4.0, 0.0]];
        let mut f = Frame {
            nodes: &nodes,
            members: &[m],
            supports: &[],
            loads: &[],
            member_loads: &[],
        };
        assert_eq!(name(f.check()), "ok");
        let bad = [Member { inertia: 0.0, ..m }];
        f.members = &bad;
        assert_eq!(name(f.check()), "members");
        let ok = [m];
        f.members = &ok;
        let ml = [MemberLoad {
            member: 1,
            fef: [0.0; 6],
        }];
        f.member_loads = &ml;
        assert_eq!(name(f.check()), "member_loads");
        let ml = [MemberLoad {
            member: 0,
            fef: [0.0, f32::INFINITY, 0.0, 0.0, 0.0, 0.0],
        }];
        f.member_loads = &ml;
        assert_eq!(name(f.check()), "member_loads");
        let rot = [Support {
            node: 1,
            fix: [false, true, false],
            spring: [0.0, 0.0, 3.0],
        }];
        f.member_loads = &[];
        f.supports = &rot;
        assert_eq!(name(f.check()), "ok");
    }

    #[test]
    fn output_checks() {
        assert_eq!(work_len(6), 42);
        let w = [0.0_f64; 42];
        let d = [0.0_f64; 6];
        assert_eq!(check_slices(6, &w, &d, &d), Ok(()));
        assert_eq!(name(check_slices(6, &w[..41], &d, &d)), "work");
        assert_eq!(name(check_slices(6, &w, &d[..5], &d)), "disp");
        assert_eq!(name(check_slices(6, &w, &d, &d[..5])), "react");
    }
}
