//! Reference tests for the 3-D frame functions.
//! No value is typed from a table. Each
//! reference is statics or a closed form of linear beam, bar and shaft theory, evaluated here;
//! the mpmath script in `docs/expansion/x43-3-d-frame-analysis.md` re-derives E1-E3, S1-S4, P1.
//! Local y lies in the plane of x and `up`, z = x cross y. End: `[u, v, w, rx, ry, rz]`.

use ricemath_frame::frame3d::{
    Frame3, Member3, MemberLoad3, NodalLoad3, Section3, Support3, amplify_p_delta_af, combine,
    global_stiffness, local_stiffness, member_end_forces, rotation, solve, solve_p_delta,
};
use ricemath_frame::{Error, work_len};

const E: f64 = 210e6;
const G: f64 = 80e6;
const A: f64 = 0.01;
const IY: f64 = 2e-5;
const IZ: f64 = 8e-5;
const J: f64 = 1e-5;
const UP: [f64; 3] = [0.0, 1.0, 0.0];
const BAR: [[f64; 3]; 2] = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]];

fn close(got: &[f64], want: &[f64], tol: f64) {
    assert_eq!(got.len(), want.len());
    let scale = want.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= tol * scale, "got {g}, want {w}");
    }
}

fn member(start: usize, end: usize) -> Member3<f64> {
    let (e, g, area, iy, iz, j, up) = (E, G, A, IY, IZ, J, UP);
    let release = [false; 12];
    Member3 {
        start,
        end,
        e,
        g,
        area,
        iy,
        iz,
        j,
        up,
        release,
    }
}

fn fixed(node: usize) -> Support3<f64> {
    let (fixed, spring) = ([true; 6], [0.0; 6]);
    Support3 {
        node,
        fixed,
        spring,
    }
}

fn frame<'a>(
    nodes: &'a [[f64; 3]],
    members: &'a [Member3<f64>],
    supports: &'a [Support3<f64>],
    loads: &'a [NodalLoad3<f64>],
) -> Frame3<'a, f64> {
    let member_loads = &[];
    Frame3 {
        nodes,
        members,
        supports,
        loads,
        member_loads,
    }
}

fn run(frame: &Frame3<'_, f64>) -> Result<(Vec<f64>, Vec<f64>), Error> {
    let n = 6 * frame.nodes.len();
    let mut work = vec![0.0; work_len(n)];
    let (mut disp, mut react) = (vec![0.0; n], vec![0.0; n]);
    solve(frame, &mut work, &mut disp, &mut react)?;
    Ok((disp, react))
}

#[test]
fn local_stiffness_matches_closed_forms() {
    let l: f64 = 3.0;
    let k = local_stiffness(E, G, A, IY, IZ, J, l).unwrap();
    let (ei_y, ei_z) = (E * IY, E * IZ);
    // Source E1: bar EA/L and shaft GJ/L. E2: bending with Iz (x-y) and Iy (x-z, ry = -dw/dx).
    for (i, j, want) in [
        (0, 6, -E * A / l),
        (3, 9, -G * J / l),
        (1, 1, 12.0 * ei_z / l.powi(3)),
        (1, 5, 6.0 * ei_z / l.powi(2)),
        (5, 11, 2.0 * ei_z / l),
        (2, 2, 12.0 * ei_y / l.powi(3)),
        (2, 4, -6.0 * ei_y / l.powi(2)),
        (4, 4, 4.0 * ei_y / l),
    ] {
        close(&[k[i][j], k[j][i]], &[want, want], 1e-12);
    }
}

#[test]
fn rotation_and_global_stiffness_follow_local_axes() {
    let vertical = rotation(BAR[0], [0.0, 0.0, 5.0], [1.0, 0.0, 0.0]).unwrap();
    // Source E3: unit vectors and cross product.
    let want = [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    close(vertical.as_flattened(), &want, 1e-12);
    let (start, end, up) = ([1.0, 2.0, 3.0], [3.0, 5.0, 9.0], [3.0, -6.0, 2.0]);
    let skew = [[2.0, 3.0, 6.0], [3.0, -6.0, 2.0], [6.0, 2.0, -3.0]].map(|r| r.map(|c| c / 7.0));
    let got = rotation(start, end, up).unwrap();
    close(got.as_flattened(), skew.as_flattened(), 1e-12);
    // Source E1, E2: the stiffness along each local axis of this member of length 7.
    let k = global_stiffness(
        Section3 {
            e: E,
            g: G,
            area: A,
            iy: IY,
            iz: IZ,
            j: J,
        },
        start,
        end,
        up,
    )
    .unwrap();
    let along = [E * A / 7.0, 12.0 * E * IZ / 343.0, 12.0 * E * IY / 343.0];
    for (axis, stiffness) in skew.iter().zip(along) {
        for row in 0..3 {
            let force: f64 = (0..3).map(|c| k[6 + row][6 + c] * axis[c]).sum();
            assert!((force - stiffness * axis[row]).abs() <= 1e-12 * along[0]);
        }
    }
}

#[test]
fn zero_length_member_and_parallel_up_are_refused() {
    let p = [1.0, 1.0, 1.0];
    // Source: a member of length zero, or with `up` along it, has no local axes.
    let local = local_stiffness(E, G, A, IY, IZ, J, 0.0);
    assert!(matches!(local, Err(Error::InvalidInput { .. })));
    let global = global_stiffness(
        Section3 {
            e: E,
            g: G,
            area: A,
            iy: IY,
            iz: IZ,
            j: J,
        },
        p,
        p,
        UP,
    );
    assert!(matches!(global, Err(Error::InvalidInput { .. })));
    let parallel = rotation(BAR[0], [0.0, 2.0, 0.0], UP);
    assert!(matches!(parallel, Err(Error::InvalidInput { .. })));
    let (members, supports) = ([member(0, 1)], [fixed(0)]);
    let solved = run(&frame(&[p, p], &members, &supports, &[]));
    assert!(matches!(solved, Err(Error::InvalidInput { .. })));
}

#[test]
fn cantilever_displacements_reactions_and_end_forces() {
    let (l, fx, fy, fz, mx): (f64, f64, f64, f64, f64) = (3.0, 7.0, -11.0, 5.0, 2.0);
    let (members, supports) = ([member(0, 1)], [fixed(0)]);
    let loads = [NodalLoad3 {
        node: 1,
        load: [fx, fy, fz, mx, 0.0, 0.0],
    }];
    let frame = frame(&BAR, &members, &supports, &loads);
    let (disp, react) = run(&frame).unwrap();
    // Source S1: FL/EA, PL^3/3EI, PL^2/2EI, TL/GJ.
    let (v, w) = (
        fy * l.powi(3) / (3.0 * E * IZ),
        fz * l.powi(3) / (3.0 * E * IY),
    );
    let (ry, rz) = (-fz * l * l / (2.0 * E * IY), fy * l * l / (2.0 * E * IZ));
    let want = [fx * l / (E * A), v, w, mx * l / (G * J), ry, rz];
    close(&disp[6..], &want, 1e-9);
    // Source: statics of the cantilever about the fixed end.
    let base = [-fx, -fy, -fz, -mx, fz * l, -fy * l];
    close(&react[..6], &base, 1e-9);
    let mut out = [[0.0; 12]];
    member_end_forces(&frame, &disp, &mut out).unwrap();
    close(&out[0][..6], &base, 1e-9);
    close(&out[0][6..], &[fx, fy, fz, mx, 0.0, 0.0], 1e-9);
}

#[test]
fn right_angle_bent_couples_bending_and_torsion() {
    let (a, b, p): (f64, f64, f64) = (2.0, 1.5, 10.0);
    let nodes = [[0.0, 0.0, 0.0], [a, 0.0, 0.0], [a, 0.0, b]];
    let (members, supports) = ([member(0, 1), member(1, 2)], [fixed(0)]);
    let loads = [NodalLoad3 {
        node: 2,
        load: [0.0, -p, 0.0, 0.0, 0.0, 0.0],
    }];
    let (disp, _) = run(&frame(&nodes, &members, &supports, &loads)).unwrap();
    // Source S2: unit load method, bending of both legs and torsion of the first.
    let want = -p * ((a.powi(3) + b.powi(3)) / (3.0 * E * IZ) + a * b * b / (G * J));
    close(&disp[13..14], &[want], 1e-9);
}

#[test]
fn spring_support_shares_the_load() {
    let (k, p): (f64, f64) = (2000.0, -12.0);
    let spring = [0.0, k, 0.0, 0.0, 0.0, 0.0];
    let supports = [
        fixed(0),
        Support3 {
            node: 1,
            fixed: [false; 6],
            spring,
        },
    ];
    let loads = [NodalLoad3 {
        node: 1,
        load: [0.0, p, 0.0, 0.0, 0.0, 0.0],
    }];
    let members = [member(0, 1)];
    let (disp, react) = run(&frame(&BAR, &members, &supports, &loads)).unwrap();
    // Source S3: spring and cantilever 3EI/L^3 in parallel.
    let u = p / (k + 3.0 * E * IZ / 27.0);
    close(&[disp[7], react[7]], &[u, -k * u], 1e-9);
}

#[test]
fn released_end_gives_propped_cantilever_under_uniform_load() {
    let (l, w): (f64, f64) = (3.0, 6.0);
    let mut hinged = member(0, 1);
    hinged.release[11] = true;
    let (members, supports) = ([hinged], [fixed(0), fixed(1)]);
    let (v, m) = (w * l / 2.0, w * l * l / 12.0);
    let fef = [0.0, v, 0.0, 0.0, 0.0, m, 0.0, v, 0.0, 0.0, 0.0, -m];
    let member_loads = [MemberLoad3 { member: 0, fef }];
    let frame = Frame3 {
        member_loads: &member_loads,
        ..frame(&BAR, &members, &supports, &[])
    };
    let (disp, react) = run(&frame).unwrap();
    // Source S4: propped cantilever, 5wL/8, wL^2/8, 3wL/8 and no moment at the hinge.
    let mut want = [0.0; 12];
    (want[1], want[5], want[7]) = (5.0 * w * l / 8.0, w * l * l / 8.0, 3.0 * w * l / 8.0);
    close(&react, &want, 1e-9);
    let mut out = [[0.0; 12]];
    member_end_forces(&frame, &disp, &mut out).unwrap();
    close(&out[0], &want, 1e-9);
}

#[test]
fn unsupported_and_released_mechanisms_are_unstable() {
    let loads = [NodalLoad3 {
        node: 1,
        load: [0.0, -1.0, 0.0, 0.0, 0.0, 0.0],
    }];
    // Source: statics, with no support, or a hinge at the only support, the member moves freely.
    let members = [member(0, 1)];
    let free = run(&frame(&BAR, &members, &[], &loads));
    assert!(matches!(free, Err(Error::Unstable { .. })));
    let mut hinged = member(0, 1);
    hinged.release[5] = true;
    let (members, supports) = ([hinged], [fixed(0)]);
    let turning = run(&frame(&BAR, &members, &supports, &loads));
    assert!(matches!(turning, Err(Error::Unstable { .. })));
}

/// A cantilever along X, L = 3, in four equal parts, with one tip load.
fn parts(load: [f64; 6], second_order: bool) -> Vec<f64> {
    let nodes: [[f64; 3]; 5] = [0.0, 0.75, 1.5, 2.25, 3.0].map(|x| [x, 0.0, 0.0]);
    let members: [Member3<f64>; 4] = core::array::from_fn(|i| member(i, i + 1));
    let (supports, loads) = ([fixed(0)], [NodalLoad3 { node: 4, load }]);
    let frame = frame(&nodes, &members, &supports, &loads);
    if !second_order {
        return run(&frame).unwrap().0;
    }
    let (mut work, mut axial) = (vec![0.0; work_len(30)], [0.0; 4]);
    let (mut disp, mut react) = (vec![0.0; 30], vec![0.0; 30]);
    solve_p_delta(
        &frame, 30, 1e-12, &mut axial, &mut work, &mut disp, &mut react,
    )
    .unwrap();
    disp
}

#[test]
fn p_delta_compression_amplifies_and_tension_stiffens() {
    // A test number: 0.3 of the smaller Euler load of the cantilever.
    let (p, h) = (0.3 * core::f64::consts::PI.powi(2) * E * IY / 36.0, 4.0);
    let squeezed = parts([-p, h, h, 0.0, 0.0, 0.0], true);
    // Source P1: H (tan kL - kL) / (P k), k = sqrt(P / EI). Four parts err below 1e-4.
    for (dof, i) in [(25, IZ), (26, IY)] {
        let k = (p / (E * i)).sqrt();
        let want = h * ((3.0 * k).tan() - 3.0 * k) / (p * k);
        close(&[squeezed[dof]], &[want], 1e-4);
    }
    // Source P1 in tension: H (kL - tanh kL) / (P k).
    let k = (p / (E * IZ)).sqrt();
    let want = h * (3.0 * k - (3.0 * k).tanh()) / (p * k);
    close(
        &[parts([p, h, 0.0, 0.0, 0.0, 0.0], true)[25]],
        &[want],
        1e-4,
    );
}

#[test]
fn p_delta_af_matches_its_formula_and_the_beam_column() {
    let l: f64 = 3.0;
    let p_cr = core::f64::consts::PI.powi(2) * E * IZ / (4.0 * l * l);
    let (p, h) = (0.3 * p_cr, 4.0);
    let first = h * l.powi(3) / (3.0 * E * IZ);
    let got = amplify_p_delta_af(first, p, p_cr).unwrap();
    close(&[got], &[first / (1.0 - p / p_cr)], 1e-12);
    // Source P1: the closed form; the amplifier is an approximation of it.
    let k = (p / (E * IZ)).sqrt();
    close(&[got], &[h * ((k * l).tan() - k * l) / (p * k)], 0.02);
    for bad in [p_cr, -1.0, f64::NAN] {
        let refused = amplify_p_delta_af(first, bad, p_cr);
        assert!(matches!(refused, Err(Error::InvalidInput { .. })));
    }
}

#[test]
fn combination_equals_solution_of_combined_loads() {
    let (dead, wind) = (
        [0.0, -10.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 4.0, 1.0, 0.0, 0.0],
    );
    // Test numbers, not the factors of any standard.
    let factors = [1.5, -0.5];
    let mut out = vec![0.0; 30];
    combine(
        &[&parts(dead, false), &parts(wind, false)],
        &factors,
        &mut out,
    )
    .unwrap();
    // Source: superposition in linear statics (first order only).
    let both = core::array::from_fn(|i| factors[0] * dead[i] + factors[1] * wind[i]);
    close(&out, &parts(both, false), 1e-9);
    // Source: a sum of vectors needs one factor per case and equal lengths.
    let uneven = combine(&[&out, &out[..1]], &factors, &mut [0.0; 30]);
    assert!(matches!(uneven, Err(Error::InvalidInput { .. })));
    let extra = combine(&[&dead], &factors, &mut [0.0; 6]);
    assert!(matches!(extra, Err(Error::InvalidInput { .. })));
}

#[test]
fn section_struct_preserves_global_stiffness_bits_and_errors() {
    // Given the six section properties, when grouped, then both precisions retain local-axis bits.
    macro_rules! check {
        ($t:ty) => {{
            let section: Section3<$t> = Section3 {
                e: 200.0,
                g: 80.0,
                area: 5.0,
                iy: 2.0,
                iz: 3.0,
                j: 1.0,
            };
            let start = [0.0; 3];
            let end = [4.0, 0.0, 0.0];
            let up = [0.0, 1.0, 0.0];
            let got = global_stiffness(section, start, end, up).unwrap();
            let local = local_stiffness::<$t>(200.0, 80.0, 5.0, 2.0, 3.0, 1.0, 4.0).unwrap();
            for (got, want) in got.as_flattened().iter().zip(local.as_flattened()) {
                assert_eq!(got.to_bits(), want.to_bits());
            }
            for bad in [0.0, -1.0, <$t>::NAN, <$t>::INFINITY] {
                for invalid in [
                    Section3 { e: bad, ..section },
                    Section3 { g: bad, ..section },
                    Section3 {
                        area: bad,
                        ..section
                    },
                    Section3 { iy: bad, ..section },
                    Section3 { iz: bad, ..section },
                    Section3 { j: bad, ..section },
                ] {
                    let Section3 {
                        e,
                        g,
                        area,
                        iy,
                        iz,
                        j,
                    } = invalid;
                    assert_eq!(
                        global_stiffness(invalid, start, end, up),
                        local_stiffness(e, g, area, iy, iz, j, 4.0)
                    );
                    assert_eq!(
                        global_stiffness(invalid, start, start, up),
                        global_stiffness(section, start, start, up)
                    );
                }
            }
        }};
    }
    check!(f64);
    check!(f32);
}

// Given the section API, when compiled and checked, then the signature and release contract hold.
#[test]
fn section_api_and_breaking_release_contract() {
    let section = Section3 {
        e: E,
        g: G,
        area: A,
        iy: IY,
        iz: IZ,
        j: J,
    };
    let stiffness = global_stiffness::<f64>;
    assert!(stiffness(section, BAR[0], BAR[1], UP).is_ok());
    assert_eq!(ricemath_frame::VERSION, "0.2.0");
    // The change log is a joined file: only the repository has the tool that shows it.
    if std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/parts.py")
        .is_file()
    {
        let notes = {
            let out = std::process::Command::new("python3")
                .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
                .current_dir(env!("CARGO_MANIFEST_DIR"))
                .output()
                .unwrap();
            assert!(out.status.success(), "{out:?}");
            String::from_utf8(out.stdout).unwrap()
        };
        let release = notes
            .split("## Rust 0.2.0\n")
            .nth(1)
            .unwrap()
            .split("\n## ")
            .next()
            .unwrap();
        assert!(
            release.contains("### Breaking changes")
                && release.contains("frame3d::global_stiffness")
        );
        assert!(release.contains("frame3d::Section3<T>"));
    }
    assert!(!include_str!("../src/frame3d.rs").contains("clippy::too_many_arguments"));
}
