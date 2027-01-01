//! Linear elastic analysis of a space (3-D) frame, with two second-order (P-Delta) methods.
//!
//! A node has the degrees of freedom `[ux, uy, uz, rx, ry, rz]`: global index `6 * node + j`.
//! Local `x` runs from the start node to the end node, local `y` lies in the plane of `x` and
//! the member vector `up`, and `z = x cross y`. A member vector of 12 values holds the start
//! end, then the end end. The element is the Euler-Bernoulli beam with a bar and a St Venant
//! shaft: `iz` is for bending in the `x-y` plane, `iy` for bending in `x-z`. No shear
//! deformation and no warping. Every input is in one consistent unit set (for example kN, m).
//!
//! Sources (source text not read by the author, locators missing):
//! J. S. Przemieniecki, "Theory of Matrix Structural Analysis"; S. P. Timoshenko and
//! J. M. Gere, "Theory of Elastic Stability".

use crate::error::{Error, check_finite, check_positive, invalid, values};
use crate::float::Float;
use crate::model::check_slices;
use crate::uncertain::Limit;

type Matrix<T> = [[T; 12]; 12];

/// Material and section properties for [`global_stiffness`].
///
/// Units: `e`, `g` force/length^2; `area` length^2; `iy`, `iz`, `j` length^4.
/// All six properties must be finite and greater than zero when used.
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::Section3;
/// let section = Section3 { e: 200.0_f64, g: 80.0, area: 1.0, iy: 1.0, iz: 1.0, j: 1.0 };
/// assert_eq!(section.area, 1.0);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Section3<T> {
    /// Young's modulus.
    pub e: T,
    /// Shear modulus.
    pub g: T,
    /// Cross-section area.
    pub area: T,
    /// Second moment of area about local `y`.
    pub iy: T,
    /// Second moment of area about local `z`.
    pub iz: T,
    /// Torsion constant.
    pub j: T,
}

/// A prismatic member of a space frame.
///
/// Units: `e`, `g` force/length^2; `area` length^2; `iy`, `iz`, `j` length^4; `up` any length.
/// Range: all six properties finite and greater than 0; `up` not along the member.
/// Citation: Przemieniecki, Theory of Matrix Structural Analysis (locator missing; not read).
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::Member3;
/// let m = Member3 { start: 0, end: 1, e: 210e6_f64, g: 80e6, area: 0.01, iy: 2e-5,
///     iz: 8e-5, j: 1e-5, up: [0.0, 1.0, 0.0], release: [false; 12] };
/// assert_eq!(m.end, 1);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Member3<T> {
    /// Index of the start node.
    pub start: usize,
    /// Index of the end node.
    pub end: usize,
    /// Young's modulus.
    pub e: T,
    /// Shear modulus.
    pub g: T,
    /// Cross-section area.
    pub area: T,
    /// Second moment of area about local `y`.
    pub iy: T,
    /// Second moment of area about local `z`.
    pub iz: T,
    /// Torsion constant.
    pub j: T,
    /// A vector in the local `x-y` plane, in global axes.
    pub up: [T; 3],
    /// `true` releases that local end component: it carries no force or moment.
    pub release: [bool; 12],
}

/// A support of one node: rigid restraints and linear springs.
///
/// Units: `spring` force/length (translations) and force*length/radian (rotations).
/// Range: `spring` finite and not negative; it has no effect on a fixed component.
/// Citation: Przemieniecki, Theory of Matrix Structural Analysis (locator missing; not read).
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::Support3;
/// let s = Support3 { node: 0, fixed: [true; 6], spring: [0.0_f64; 6] };
/// assert!(s.fixed[5]);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Support3<T> {
    /// Index of the node.
    pub node: usize,
    /// `true` holds that global component at zero.
    pub fixed: [bool; 6],
    /// Spring stiffness of each global component.
    pub spring: [T; 6],
}

/// A load on one node in global axes, `[Fx, Fy, Fz, Mx, My, Mz]`.
///
/// Units: force, force*length. Range: finite.
/// Citation: Przemieniecki, Theory of Matrix Structural Analysis (locator missing; not read).
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::NodalLoad3;
/// let p = NodalLoad3 { node: 1, load: [0.0, -10.0_f64, 0.0, 0.0, 0.0, 0.0] };
/// assert_eq!(p.node, 1);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct NodalLoad3<T> {
    /// Index of the node.
    pub node: usize,
    /// The three forces and three moments.
    pub load: [T; 6],
}

/// The fixed-end forces of a load on one member: they act on the member, in local axes.
///
/// Units: force, force*length. Range: finite. Loads of one member add.
/// Citation: Przemieniecki, Theory of Matrix Structural Analysis (locator missing; not read).
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::MemberLoad3;
/// // Uniform load 6 along local -y on a member of length 3: wL/2 and wL^2/12.
/// let (v, m) = (9.0_f64, 4.5);
/// let q = MemberLoad3 { member: 0, fef: [0.0, v, 0.0, 0.0, 0.0, m, 0.0, v, 0.0, 0.0, 0.0, -m] };
/// assert_eq!(q.fef[1], q.fef[7]);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct MemberLoad3<T> {
    /// Index of the member.
    pub member: usize,
    /// Forces of the member with both ends held.
    pub fef: [T; 12],
}

/// A space frame: borrowed nodes, members, supports and loads.
///
/// Units: node coordinates are lengths. Range: finite; every index in range; no member of
/// length zero. Citation: Przemieniecki, Theory of Matrix Structural Analysis (locator
/// missing; not read).
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::Frame3;
/// let f = Frame3::<f64> { nodes: &[[0.0; 3]], members: &[], supports: &[], loads: &[],
///     member_loads: &[] };
/// assert_eq!(f.nodes.len(), 1);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Frame3<'a, T> {
    /// Node coordinates `[x, y, z]`.
    pub nodes: &'a [[T; 3]],
    /// Members.
    pub members: &'a [Member3<T>],
    /// Supports.
    pub supports: &'a [Support3<T>],
    /// Nodal loads.
    pub loads: &'a [NodalLoad3<T>],
    /// Member loads.
    pub member_loads: &'a [MemberLoad3<T>],
}

fn get<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}

fn add<T: Float>(a: &mut [T], i: usize, v: T) {
    if let Some(x) = a.get_mut(i) {
        *x = *x + v;
    }
}

fn dot<T: Float>(a: &[T], b: &[T]) -> T {
    a.iter().zip(b).fold(T::ZERO, |s, (x, y)| s + *x * *y)
}

fn norm<T: Float>(v: [T; 3]) -> T {
    v[0].hypot(v[1]).hypot(v[2])
}

fn cross<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The length and the local axes (rows) of a member.
fn axes<T: Float>(start: [T; 3], end: [T; 3], up: [T; 3]) -> Result<(T, [[T; 3]; 3]), Error> {
    check_finite("start", &start)?;
    check_finite("end", &end)?;
    check_finite("up", &up)?;
    let d: [T; 3] = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let l = norm(d);
    check_positive("end", l).map_err(|_| invalid("end", "gives a member of length zero"))?;
    let x = d.map(|v| v / l);
    let size = norm(up);
    let along = dot(&up, &x);
    let p: [T; 3] = [
        up[0] - along * x[0],
        up[1] - along * x[1],
        up[2] - along * x[2],
    ];
    let height = norm(p);
    if !(size.is_finite() && height > T::from_f64(64.0) * T::EPSILON * size) {
        return Err(invalid("up", "must not be zero or along the member"));
    }
    let y = p.map(|v| v / height);
    Ok((l, [x, y, cross(x, y)]))
}

/// Gives the local axes of a member as the rows `x`, `y`, `z` of a rotation matrix.
///
/// Units: `start`, `end` lengths; `up` any length; the result has no unit. Range: finite,
/// `start` differs from `end`, `up` not along the member. Citation: Przemieniecki, Theory of
/// Matrix Structural Analysis (locator missing; not read).
///
/// # Usage
///
/// Multiply a global vector by the result to get the local vector.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a value that is not finite, a length of zero, or `up` along
/// the member.
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::rotation;
/// let r = rotation([0.0_f64; 3], [2.0, 0.0, 0.0], [0.0, 1.0, 0.0]).unwrap();
/// assert_eq!(r, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
/// ```
///
/// # See also
///
/// [`global_stiffness`].
///
/// # References
/// - Method: `docs/methods/frame3d.md`, section `rotation`.
/// - Kind: derived.
/// - see-also: work `przemieniecki1968` (docs/pages/bibliography.md), locator missing; read: none.
pub fn rotation<T: Float>(start: [T; 3], end: [T; 3], up: [T; 3]) -> Result<[[T; 3]; 3], Error> {
    axes(start, end, up).map(|(_, r)| r)
}

/// Adds a symmetric bending block on the local components `[v1, r1, v2, r2]`.
/// `sign` is the sign of the coupling of translation and rotation (-1 in the `x-z` plane).
fn bending<T: Float>(k: &mut Matrix<T>, at: [usize; 4], block: [[T; 4]; 4], sign: T) {
    let flip = [T::ONE, sign, T::ONE, sign];
    for ((i, row), si) in at.into_iter().zip(block).zip(flip) {
        for ((j, v), sj) in at.into_iter().zip(row).zip(flip) {
            if let Some(x) = k.get_mut(i).and_then(|r| r.get_mut(j)) {
                *x = *x + si * sj * v;
            }
        }
    }
}

fn elastic<T: Float>(e: T, g: T, area: T, iy: T, iz: T, j: T, l: T) -> Matrix<T> {
    let mut k = [[T::ZERO; 12]; 12];
    for (a, b, s) in [(0, 6, e * area / l), (3, 9, g * j / l)] {
        for (r, c, v) in [(a, a, s), (b, b, s), (a, b, -s), (b, a, -s)] {
            if let Some(x) = k.get_mut(r).and_then(|row| row.get_mut(c)) {
                *x = v;
            }
        }
    }
    let n = T::from_f64;
    for (at, inertia, sign) in [([1, 5, 7, 11], iz, T::ONE), ([2, 4, 8, 10], iy, -T::ONE)] {
        let ei = e * inertia;
        let (a, b) = (n(12.0) * ei / l / l / l, n(6.0) * ei / l / l);
        let (c, d) = (n(4.0) * ei / l, n(2.0) * ei / l);
        let block = [[a, b, -a, b], [b, c, -b, d], [-a, -b, a, -b], [b, d, -b, c]];
        bending(&mut k, at, block, sign);
    }
    k
}

/// Adds the consistent geometric stiffness of the axial force `axial` (tension positive).
fn add_geometric<T: Float>(k: &mut Matrix<T>, axial: T, l: T) {
    let n = T::from_f64;
    let f = axial / (n(30.0) * l);
    let (a, b) = (n(36.0) * f, n(3.0) * l * f);
    let (c, d) = (n(4.0) * l * l * f, -l * l * f);
    let block = [[a, b, -a, b], [b, c, -b, d], [-a, -b, a, -b], [b, d, -b, c]];
    bending(k, [1, 5, 7, 11], block, T::ONE);
    bending(k, [2, 4, 8, 10], block, -T::ONE);
}

fn check_section<T: Float>(e: T, g: T, area: T, iy: T, iz: T, j: T) -> Result<(), Error> {
    for (name, v) in [
        ("e", e),
        ("g", g),
        ("area", area),
        ("iy", iy),
        ("iz", iz),
        ("j", j),
    ] {
        check_positive(name, v)?;
    }
    Ok(())
}

/// Gives the 12 x 12 stiffness matrix of a member in local axes.
///
/// Units: `e`, `g` force/length^2; `area` length^2; `iy`, `iz`, `j` length^4; `l` length.
/// Range: all finite and greater than 0. Citation: Przemieniecki, Theory of Matrix
/// Structural Analysis (locator missing; not read).
///
/// # Usage
///
/// Order: `[u, v, w, rx, ry, rz]` of the start end, then of the end end.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a value out of range; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::local_stiffness;
/// let k = local_stiffness(200.0_f64, 80.0, 1.0, 1.0, 1.0, 1.0, 2.0).unwrap();
/// assert_eq!(k[0][0], 100.0); // EA / l
/// ```
///
/// # See also
///
/// [`global_stiffness`].
///
/// # References
/// - Method: `docs/methods/frame3d.md`, section `local_stiffness`.
/// - Kind: derived.
/// - see-also: work `przemieniecki1968` (docs/pages/bibliography.md), locator missing; read: none.
pub fn local_stiffness<T: Float>(
    e: T,
    g: T,
    area: T,
    iy: T,
    iz: T,
    j: T,
    l: T,
) -> Result<[[T; 12]; 12], Error> {
    check_section(e, g, area, iy, iz, j)?;
    check_positive("l", l)?;
    let k = elastic(e, g, area, iy, iz, j, l);
    for row in k {
        values(row)?;
    }
    Ok(k)
}

/// Turns a member vector from global to local axes (`r` rows are the local axes).
fn to_local<T: Float>(r: &[[T; 3]; 3], v: [T; 12]) -> [T; 12] {
    let mut out = [T::ZERO; 12];
    for (o, part) in out.chunks_exact_mut(3).zip(v.chunks_exact(3)) {
        for (x, axis) in o.iter_mut().zip(r) {
            *x = dot(axis, part);
        }
    }
    out
}

/// The transposed rotation of [`to_local`].
fn to_global<T: Float>(r: &[[T; 3]; 3], v: [T; 12]) -> [T; 12] {
    let t = core::array::from_fn(|i| core::array::from_fn(|j| get(r.get(j).map_or(&[], |a| a), i)));
    to_local(&t, v)
}

fn transpose<T: Float>(k: &Matrix<T>) -> Matrix<T> {
    core::array::from_fn(|i| core::array::from_fn(|j| get(k.get(j).map_or(&[], |a| a), i)))
}

/// `T^T k T` for a symmetric `k`.
fn rotate_matrix<T: Float>(r: &[[T; 3]; 3], k: &Matrix<T>) -> Matrix<T> {
    let half = k.map(|row| to_global(r, row));
    transpose(&transpose(&half).map(|row| to_global(r, row)))
}

/// Gives the 12 x 12 stiffness matrix of a member in global axes.
///
/// Units and ranges as [`local_stiffness`] and [`rotation`]. Citation: Przemieniecki, Theory
/// of Matrix Structural Analysis (locator missing; not read).
///
/// # Usage
///
/// Use to assemble your own system; [`solve`] does this for a model.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a value out of range; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::{Section3, global_stiffness};
/// let section = Section3 { e: 200.0_f64, g: 80.0, area: 1.0, iy: 1.0, iz: 1.0, j: 1.0 };
/// let k = global_stiffness(section, [0.0; 3], [0.0, 2.0, 0.0],
///     [1.0, 0.0, 0.0]).unwrap();
/// assert_eq!(k[1][1], 100.0); // EA / l along global Y
/// ```
///
/// # See also
///
/// [`local_stiffness`], [`rotation`].
///
/// # References
/// - Method: `docs/methods/frame3d.md`, section `global_stiffness`.
/// - Kind: derived.
/// - see-also: work `przemieniecki1968` (docs/pages/bibliography.md), locator missing; read: none.
pub fn global_stiffness<T: Float>(
    section: Section3<T>,
    start: [T; 3],
    end: [T; 3],
    up: [T; 3],
) -> Result<[[T; 12]; 12], Error> {
    let (l, r) = axes(start, end, up)?;
    let Section3 {
        e,
        g,
        area,
        iy,
        iz,
        j,
    } = section;
    let k = rotate_matrix(&r, &local_stiffness(e, g, area, iy, iz, j, l)?);
    for row in k {
        values(row)?;
    }
    Ok(k)
}

fn node<T: Float>(f: &Frame3<'_, T>, i: usize) -> [T; 3] {
    f.nodes.get(i).copied().unwrap_or([T::ZERO; 3])
}

fn check<T: Float>(f: &Frame3<'_, T>) -> Result<(), Error> {
    let n = f.nodes.len();
    for p in f.nodes {
        check_finite("nodes", p)?;
    }
    for m in f.members {
        if m.start >= n || m.end >= n {
            return Err(invalid("members", "node index out of range"));
        }
        check_section(m.e, m.g, m.area, m.iy, m.iz, m.j)?;
        axes(node(f, m.start), node(f, m.end), m.up)?;
    }
    for s in f.supports {
        let valid = |v: &T| v.is_finite() && *v >= T::ZERO;
        if s.node >= n || !s.spring.iter().all(valid) {
            return Err(invalid("supports", "bad node index or spring"));
        }
    }
    for p in f.loads {
        if p.node >= n {
            return Err(invalid("loads", "node index out of range"));
        }
        check_finite("loads", &p.load)?;
    }
    for q in f.member_loads {
        if q.member >= f.members.len() {
            return Err(invalid("member_loads", "member index out of range"));
        }
        check_finite("member_loads", &q.fef)?;
    }
    Ok(())
}

fn restraint<T: Float>(f: &Frame3<'_, T>, d: usize) -> (bool, T) {
    let (mut fixed, mut spring) = (false, T::ZERO);
    for s in f.supports.iter().filter(|s| s.node == d / 6) {
        fixed |= s.fixed.get(d % 6).copied().unwrap_or(false);
        spring = spring + get(&s.spring, d % 6);
    }
    (fixed, spring)
}

/// The number of the free dof `d` in the reduced system.
fn free<T: Float>(f: &Frame3<'_, T>, d: usize) -> Option<usize> {
    (!restraint(f, d).0).then(|| (0..d).filter(|&i| !restraint(f, i).0).count())
}

fn dofs<T>(m: &Member3<T>) -> [usize; 12] {
    core::array::from_fn(|i| 6 * if i < 6 { m.start } else { m.end } + i % 6)
}

/// A member after static condensation of its released components.
struct Parts<T> {
    r: [[T; 3]; 3],
    k: Matrix<T>,
    fef: [T; 12],
}

fn parts<T: Float>(
    f: &Frame3<'_, T>,
    i: usize,
    m: &Member3<T>,
    axial: T,
) -> Result<Parts<T>, Error> {
    let (l, r) = axes(node(f, m.start), node(f, m.end), m.up)?;
    let mut k = elastic(m.e, m.g, m.area, m.iy, m.iz, m.j, l);
    let original = k;
    add_geometric(&mut k, axial, l);
    let mut fef = [T::ZERO; 12];
    for q in f.member_loads.iter().filter(|q| q.member == i) {
        for (v, x) in fef.iter_mut().zip(q.fef) {
            *v = *v + x;
        }
    }
    let limit = T::from_f64(crate::linalg::PIVOT_ULPS) * T::EPSILON;
    let released = m.release.into_iter().zip(dofs(m)).enumerate();
    for (c, (_, dof)) in released.filter(|(_, (on, _))| *on) {
        let row = k.get(c).copied().unwrap_or([T::ZERO; 12]);
        let pivot = get(&row, c);
        let first = get(original.get(c).map_or(&[], |a| a), c);
        // NaN fails the test too.
        let pivot_ok = pivot > limit * first;
        if !pivot_ok {
            return Err(Error::Unstable { dof });
        }
        let force = get(&fef, c);
        for ((out, v), with) in k.iter_mut().zip(fef.iter_mut()).zip(row) {
            let ratio = with / pivot;
            *v = *v - ratio * force;
            for (x, y) in out.iter_mut().zip(row) {
                *x = *x - ratio * y;
            }
        }
        for (j, out) in k.iter_mut().enumerate() {
            if j == c {
                *out = [T::ZERO; 12];
            } else if let Some(x) = out.get_mut(c) {
                *x = T::ZERO;
            }
        }
        if let Some(v) = fef.get_mut(c) {
            *v = T::ZERO;
        }
    }
    Ok(Parts { r, k, fef })
}

/// Local end forces `k T u + fef`.
fn forces<T: Float>(p: &Parts<T>, ds: [usize; 12], u: &[T]) -> Result<[T; 12], Error> {
    let ul = to_local(&p.r, ds.map(|d| get(u, d)));
    let mut q = p.fef;
    for (v, row) in q.iter_mut().zip(&p.k) {
        *v = *v + dot(row, &ul);
    }
    values(q)
}

/// Assembles and solves; returns the largest change and the largest size of `disp`.
fn step<T: Float>(
    f: &Frame3<'_, T>,
    axial: &[T],
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(T, T), Error> {
    let n = 6 * f.nodes.len();
    let nf = (0..n).filter(|&d| !restraint(f, d).0).count();
    let (matrix, rest) = work.split_at_mut(nf * nf);
    let (rhs, _) = rest.split_at_mut(nf);
    matrix.fill(T::ZERO);
    rhs.fill(T::ZERO);
    for (i, m) in f.members.iter().enumerate() {
        let p = parts(f, i, m, get(axial, i))?;
        let kg = rotate_matrix(&p.r, &p.k);
        let fg = to_global(&p.r, p.fef);
        let ds = dofs(m);
        for ((d, v), row) in ds.into_iter().zip(fg).zip(kg) {
            if let Some(a) = free(f, d) {
                add(rhs, a, -v);
                for (d, x) in ds.into_iter().zip(row) {
                    if let Some(b) = free(f, d) {
                        add(matrix, a * nf + b, x);
                    }
                }
            }
        }
    }
    for p in f.loads {
        for (j, v) in p.load.into_iter().enumerate() {
            if let Some(a) = free(f, 6 * p.node + j) {
                add(rhs, a, v);
            }
        }
    }
    for d in 0..n {
        if let Some(a) = free(f, d) {
            add(matrix, a * nf + a, restraint(f, d).1);
        }
    }
    crate::linalg::ldlt_solve(matrix, rhs).map_err(|e| match e {
        Error::Unstable { dof } => Error::Unstable {
            dof: (0..n).filter(|&d| !restraint(f, d).0).nth(dof).unwrap_or(n),
        },
        other => other,
    })?;
    let (mut change, mut size) = (T::ZERO, T::ZERO);
    for (d, u) in disp.iter_mut().enumerate() {
        let next = free(f, d).map_or(T::ZERO, |a| get(rhs, a));
        values([next])?;
        if (next - *u).abs() > change {
            change = (next - *u).abs();
        }
        if next.abs() > size {
            size = next.abs();
        }
        *u = next;
    }
    react.fill(T::ZERO);
    for (i, m) in f.members.iter().enumerate() {
        let p = parts(f, i, m, get(axial, i))?;
        let ds = dofs(m);
        let q = to_global(&p.r, forces(&p, ds, disp)?);
        for (d, v) in ds.into_iter().zip(q) {
            add(react, d, v);
        }
    }
    for p in f.loads {
        for (j, v) in p.load.into_iter().enumerate() {
            add(react, 6 * p.node + j, -v);
        }
    }
    for (d, r) in react.iter_mut().enumerate() {
        let (fixed, spring) = restraint(f, d);
        if !fixed {
            *r = -(spring * get(disp, d));
        }
        values([*r])?;
    }
    Ok((change, size))
}

/// Solves a space frame to first order: displacements and support reactions.
///
/// Units: as the model; `disp` lengths and radians, `react` forces and force*length.
/// Range: `work` holds [`work_len`](crate::work_len)`(n)` values, `disp` and `react` hold
/// `n = 6 * nodes`. A free component without a spring has a reaction of 0. Citation:
/// Przemieniecki, Theory of Matrix Structural Analysis (locator missing; not read).
///
/// # Usage
///
/// Member loads are local fixed-end forces. Then call [`member_end_forces`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad model or buffer length; [`Error::Unstable`] for a
/// mechanism (`dof` is global); [`Error::NoValue`] for a result that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::{Frame3, Member3, NodalLoad3, Support3, solve};
/// let m = Member3 { start: 0, end: 1, e: 210e6_f64, g: 80e6, area: 0.01, iy: 2e-5,
///     iz: 8e-5, j: 1e-5, up: [0.0, 1.0, 0.0], release: [false; 12] };
/// let f = Frame3 {
///     nodes: &[[0.0; 3], [3.0, 0.0, 0.0]],
///     members: &[m],
///     supports: &[Support3 { node: 0, fixed: [true; 6], spring: [0.0; 6] }],
///     loads: &[NodalLoad3 { node: 1, load: [0.0, -10.0, 0.0, 0.0, 0.0, 0.0] }],
///     member_loads: &[],
/// };
/// let (mut work, mut disp, mut react) = ([0.0; 156], [0.0; 12], [0.0; 12]);
/// solve(&f, &mut work, &mut disp, &mut react).unwrap();
/// assert!((disp[7] + 270.0 / (3.0 * 16800.0)).abs() < 1e-12); // -P l^3 / (3 EI)
/// ```
///
/// # See also
///
/// [`solve_p_delta_gs`], [`member_end_forces`], [`combine`].
///
/// # References
/// - Method: `docs/methods/frame3d.md`, section `solve`.
/// - Kind: derived.
/// - see-also: work `przemieniecki1968` (docs/pages/bibliography.md), locator missing; read: none.
pub fn solve<T: Float>(
    frame: &Frame3<'_, T>,
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<(), Error> {
    check(frame)?;
    check_slices(6 * frame.nodes.len(), work, disp, react)?;
    step(frame, &[], work, disp, react).map(|_| ())
}

/// Solves to second order by the geometric-stiffness (`gs`) P-Delta iteration.
///
/// Units: as [`solve`]; `axial` force, tension positive; `tol` no unit. Range: `max_iter`
/// at least 1; `tol` finite and greater than 0; one `axial` value per member. Method:
/// the consistent geometric stiffness of bending in both planes is added to each member
/// (no torsion term), and the axial forces are updated until
/// `max|d_new - d_old| <= tol * max|d_new|`. Split a compressed member into about 4 parts.
/// Citation: Przemieniecki, Theory of Matrix Structural Analysis (locator missing; not read).
///
/// # Usage
///
/// Returns the number of solves. `axial` receives the forces; `react` is second order.
/// [`member_end_forces`] stays first order (elastic stiffness only).
///
/// # Errors
///
/// [`Error::InvalidInput`] for bad input; [`Error::Unstable`] for a mechanism or a load
/// above the elastic critical load; [`Error::NoValue`] on overflow or no convergence.
/// An error may leave partial outputs.
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::{Frame3, solve_p_delta_gs};
/// let f = Frame3::<f64> { nodes: &[], members: &[], supports: &[], loads: &[],
///     member_loads: &[] };
/// let n = solve_p_delta_gs(&f, 10, 1e-9, &mut [], &mut [], &mut [], &mut []).unwrap();
/// assert_eq!(n, 1);
/// ```
///
/// # See also
///
/// [`amplify_p_delta_af`], [`solve`].
///
/// # References
/// - Method: `docs/methods/frame3d.md`, section `solve_p_delta_gs`.
/// - Kind: derived.
/// - see-also: work `timoshenko1961` (docs/pages/bibliography.md), locator missing; read: none.
pub fn solve_p_delta_gs<T: Float>(
    frame: &Frame3<'_, T>,
    max_iter: usize,
    tol: T,
    axial: &mut [T],
    work: &mut [T],
    disp: &mut [T],
    react: &mut [T],
) -> Result<usize, Error> {
    check(frame)?;
    if max_iter == 0 {
        return Err(invalid("max_iter", "must be at least one"));
    }
    check_positive("tol", tol)?;
    if axial.len() != frame.members.len() {
        return Err(invalid("axial", "must hold one value per member"));
    }
    check_slices(6 * frame.nodes.len(), work, disp, react)?;
    axial.fill(T::ZERO);
    disp.fill(T::ZERO);
    for iteration in 1..=max_iter {
        let (change, size) = step(frame, axial, work, disp, react)?;
        for (i, (m, a)) in frame.members.iter().zip(axial.iter_mut()).enumerate() {
            let q = forces(&parts(frame, i, m, *a)?, dofs(m), disp)?;
            *a = q[6] * T::HALF - q[0] * T::HALF;
        }
        if change / tol <= size {
            return Ok(iteration);
        }
    }
    Err(Error::NoValue {
        reason: "P-Delta iteration did not converge",
    })
}

/// The name that the reference tests use for [`solve_p_delta_gs`].
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::{Frame3, solve_p_delta};
/// let f = Frame3::<f64> { nodes: &[], members: &[], supports: &[], loads: &[],
///     member_loads: &[] };
/// assert_eq!(solve_p_delta(&f, 1, 1e-9, &mut [], &mut [], &mut [], &mut []), Ok(1));
/// ```
pub use self::solve_p_delta_gs as solve_p_delta;

/// Amplifies a first-order sway value by the amplified first-order (`af`) P-Delta method:
/// `first_order / (1 - p / p_cr)`.
///
/// Units: `first_order` any (deflection or sway moment), the result has the same unit; `p`,
/// `p_cr` force. Range: `0 <= p < p_cr`, all finite; `p` is compression, `p_cr` the elastic
/// critical load of the same sway mode. It is an approximation: use it for a sway result
/// only, not for an axial or torsion result. Citation: Timoshenko and Gere, Theory of
/// Elastic Stability (locator missing; not read).
///
/// # Usage
///
/// Get `first_order` from [`solve`]; the caller gives `p_cr`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a value out of range; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::amplify_p_delta_af;
/// assert_eq!(amplify_p_delta_af(3.0_f64, 50.0, 100.0), Ok(6.0));
/// ```
///
/// # See also
///
/// [`solve_p_delta_gs`].
///
/// # References
/// - Method: `docs/methods/frame3d.md`, section `amplify_p_delta_af`.
/// - Kind: derived.
/// - see-also: work `timoshenko1961` (docs/pages/bibliography.md), locator missing; read: none.
pub fn amplify_p_delta_af<T: Float>(first_order: T, p: T, p_cr: T) -> Result<T, Error> {
    check_finite("first_order", &[first_order])?;
    check_positive("p_cr", p_cr)?;
    if !(p >= T::ZERO && p < p_cr) {
        return Err(invalid("p", "must be at least 0 and less than p_cr"));
    }
    let [v] = values([first_order / (T::ONE - p / p_cr)])?;
    Ok(v)
}

/// Gives the local end forces of each member, `k T u + fef`, to first order.
///
/// Units: force, force*length; they act on the member, in local axes. Range: `disp` holds
/// `6 * nodes` finite values, `out` one vector per member. Citation: Przemieniecki, Theory
/// of Matrix Structural Analysis (locator missing; not read).
///
/// # Usage
///
/// Give the `disp` of [`solve`] for the same frame.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad model or length; [`Error::Unstable`] for releases that
/// leave a member free; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::{Frame3, member_end_forces};
/// let f = Frame3::<f64> { nodes: &[], members: &[], supports: &[], loads: &[],
///     member_loads: &[] };
/// assert_eq!(member_end_forces(&f, &[], &mut []), Ok(()));
/// ```
///
/// # See also
///
/// [`solve`].
///
/// # References
/// - Method: `docs/methods/frame3d.md`, section `frame3dmember_end_forces`.
/// - Kind: derived.
/// - see-also: work `przemieniecki1968` (docs/pages/bibliography.md), locator missing; read: none.
pub fn member_end_forces<T: Float>(
    frame: &Frame3<'_, T>,
    disp: &[T],
    out: &mut [[T; 12]],
) -> Result<(), Error> {
    check(frame)?;
    if disp.len() != 6 * frame.nodes.len() {
        return Err(invalid("disp", "must hold one value per degree of freedom"));
    }
    check_finite("disp", disp)?;
    if out.len() != frame.members.len() {
        return Err(invalid("out", "must hold one vector per member"));
    }
    for (i, (m, q)) in frame.members.iter().zip(out).enumerate() {
        *q = forces(&parts(frame, i, m, T::ZERO)?, dofs(m), disp)?;
    }
    Ok(())
}

/// Adds result vectors of load cases, each times its factor (linear superposition).
///
/// Units: each case in one unit set, factors no unit. Range: finite; one factor per case;
/// every case as long as `out`. Valid for first-order results only. The factors are the
/// caller's numbers. Citation: Przemieniecki, Theory of Matrix Structural Analysis (locator
/// missing; not read).
///
/// # Usage
///
/// Give the `disp` or `react` vectors of [`solve`] for one model.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a wrong length or a value that is not finite;
/// [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_frame::frame3d::combine;
/// let mut out = [0.0_f64];
/// combine(&[&[2.0], &[10.0]], &[3.0, 0.5], &mut out).unwrap();
/// assert_eq!(out, [11.0]);
/// ```
///
/// # See also
///
/// [`solve`].
///
/// # References
/// - Method: `docs/methods/frame3d.md`, section `combine`.
/// - Kind: derived.
/// - see-also: work `przemieniecki1968` (docs/pages/bibliography.md), locator missing; read: none.
pub fn combine<T: Float>(cases: &[&[T]], factors: &[T], out: &mut [T]) -> Result<(), Error> {
    if cases.iter().any(|c| c.len() != out.len()) {
        return Err(invalid("cases", "each case must be as long as out"));
    }
    for c in cases {
        check_finite("cases", c)?;
    }
    if factors.len() != cases.len() {
        return Err(invalid("factors", "must hold one value per case"));
    }
    check_finite("factors", factors)?;
    for (i, x) in out.iter_mut().enumerate() {
        let sum = cases
            .iter()
            .zip(factors)
            .fold(T::ZERO, |s, (c, f)| s + *f * get(c, i));
        [*x] = values([sum])?;
    }
    Ok(())
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::frame3d", plain = local_stiffness, u = local_stiffness_u, propagate = local_stiffness_propagate,
    inputs = [e, g, area, iy, iz, j, l], n = 7, m = 144,
    limits = |_: &[f64; 7]| [Limit::POSITIVE; 7], ret = [[crate::uncertain::Field<T>; 12]; 12], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(80.0_f64, 0.01).unwrap(), Measured::new(0.01_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(0.0003_f64, 0.01).unwrap(), Measured::new(0.0001_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()", args = "200.0_f64, 80.0_f64, 0.01_f64, 0.0002_f64, 0.0003_f64, 0.0001_f64, 4.0_f64", eargs = "",
    peek = "u[0][0].unwrap().value.to_bits() == plain[0][0].to_bits()", extra = [], uses = "",
}

crate::shape::uncertain_fn! {
    module = "ricemath_frame::frame3d", plain = amplify_p_delta_af, u = amplify_p_delta_af_u, propagate = amplify_p_delta_af_propagate,
    inputs = [first_order, p, p_cr], n = 3, m = 1,
    limits = |&[_f, p, p_cr]: &[f64; 3]| [Limit::NONE, Limit::between(0.0, false, p_cr, true), Limit { lo: Some((p, true)), hi: None }], ret = crate::uncertain::Uncertain<T>, flat = crate::shape::flat_one, shape = crate::shape::shape_one,
    margs = "Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(10.0_f64, 0.01).unwrap(), Measured::new(100.0_f64, 0.01).unwrap()", args = "2.0_f64, 10.0_f64, 100.0_f64", eargs = "",
    peek = "u.value.to_bits() == plain.to_bits()", extra = [], uses = "",
}

/// The plain function with one real argument for each input (the wrapper of the `_u` form).
fn global_stiffness_flat<D: Float>(v: [D; 15]) -> Result<[[D; 12]; 12], Error> {
    let [e, g, area, iy, iz, j, s0, s1, s2, t0, t1, t2, u0, u1, u2] = v;
    global_stiffness(
        Section3 {
            e,
            g,
            area,
            iy,
            iz,
            j,
        },
        [s0, s1, s2],
        [t0, t1, t2],
        [u0, u1, u2],
    )
}

crate::shape::uncertain_flat! {
    module = "ricemath_frame::frame3d", plain = global_stiffness, call = global_stiffness_flat, u = global_stiffness_u, propagate = global_stiffness_propagate,
    inputs = [e, g, area, iy, iz, j, s0, s1, s2, t0, t1, t2, u0, u1, u2], n = 15, m = 144,
    limits = |&[_e, _g, _area, _iy, _iz, _j, _s0, _s1, _s2, _t0, _t1, _t2, _u0, _u1, _u2]: &[f64; 15]| [Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::POSITIVE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE, Limit::NONE], ret = [[crate::uncertain::Field<T>; 12]; 12], flat = crate::shape::flat_mat, shape = |p| Ok(crate::shape::shape_mat(p)),
    margs = "Measured::new(200.0_f64, 0.01).unwrap(), Measured::new(80.0_f64, 0.01).unwrap(), Measured::new(0.01_f64, 0.01).unwrap(), Measured::new(0.0002_f64, 0.01).unwrap(), Measured::new(0.0003_f64, 0.01).unwrap(), Measured::new(0.0001_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap(), Measured::new(0.0_f64, 0.01).unwrap()", pargs = "ricemath_frame::frame3d::Section3 { e: 200.0_f64, g: 80.0, area: 0.01, iy: 0.0002, iz: 0.0003, j: 0.0001 }, [0.0, 0.0, 0.0], [0.0, 4.0, 0.0], [1.0, 0.0, 0.0]", args = "200.0_f64, 80.0_f64, 0.01_f64, 0.0002_f64, 0.0003_f64, 0.0001_f64, 0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64, 4.0_f64, 0.0_f64, 1.0_f64, 0.0_f64, 0.0_f64", eargs = "",
    peek = "u[0][0].unwrap().value.to_bits() == plain[0][0].to_bits()", extra = [], uses = "",
}

#[rustfmt::skip]
#[path = "generated/frame3d.rs"]
mod forms;
pub use forms::*;
