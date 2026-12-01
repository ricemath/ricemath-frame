//! Runnable README examples and documentation acceptance checks.

// Given the README cantilever, when solved, then displacement matches PL^3/(3EI).
#[test]
fn readme_quick_start_block_1() {
    use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame_solve, work_len};
    let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
    let members = [Member {
        start: 0,
        end: 1,
        e: 100.0,
        area: 2.0,
        inertia: 4.0,
        release: Release::Neither,
    }];
    let supports = [Support {
        node: 0,
        fix: [true; 3],
        spring: [0.0; 3],
    }];
    let loads = [NodalLoad {
        node: 1,
        force: [0.0, -10.0, 0.0],
    }];
    let frame = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let mut work = [0.0; work_len(6)];
    let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
    assert!(frame_solve(&frame, &mut work, &mut disp, &mut react).is_ok());
    assert!((disp[4] + 1.0 / 15.0).abs() < 1e-12);
}

// Given root exports, when reading the index, then every exported free function has a row.
#[test]
fn readme_indexes_root_functions() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let names = statement.rsplit('{').next().unwrap_or_default();
        for name in names.trim_end_matches('}').split(',').map(str::trim) {
            let name = name.rsplit("::").next().unwrap_or_default();
            if name.starts_with(char::is_lowercase) {
                assert!(
                    readme.contains(&format!("| `{name}` |")),
                    "missing index row: {name}"
                );
            }
        }
    }
    let headings: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## What you can compute",
            "## Install and solve a plane frame",
            "## Function index",
            "## Errors and input rules",
            "## Accuracy and validation",
            "## Citations and licence",
        ]
    );
}

// Given metadata, when checked, then search fields meet the requested size limits.
#[test]
fn package_search_metadata_limits() {
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (document, limit) in [(cargo, 200), (metadata, 350)] {
        let description = document
            .lines()
            .find(|line| line.starts_with("description = "));
        assert!(description.is_some_and(|line| {
            let value = line.trim_start_matches("description = ").trim_matches('"');
            !value.is_empty() && value.chars().count() <= limit
        }));
    }
    for (document, key, minimum, maximum) in [
        (cargo, "keywords", 1, 5),
        (metadata, "topics", 1, 20),
        (metadata, "search_phrases", 10, 20),
    ] {
        let values: Vec<_> = document
            .split_once(&format!("{key} = ["))
            .and_then(|(_, rest)| rest.split_once(']'))
            .map(|(list, _)| {
                list.split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        assert!(
            (minimum..=maximum).contains(&values.len()),
            "invalid {key} count"
        );
    }
}

// Given the reserved guide paths, when read, then each task has a runnable example and input/error/accuracy guidance.
#[test]
fn guides_cover_readme_tasks() {
    for name in [
        "solve-plane-frames-and-trusses",
        "element-stiffness-and-end-releases",
        "fixed-end-forces-from-member-loads",
        "beam-section-forces-and-deflection",
    ] {
        let path = format!("{}/docs/guide/{name}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).unwrap_or_default();
        for required in [
            "# ",
            "```rust\n",
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(guide.contains(required), "{name}: missing {required}");
        }
        assert!(guide.lines().count() <= 70, "{name}: too long");
        // Given a reported maximum, when the table is read, then both float columns match the report.
        let report = include_str!("../docs/validation-report.json");
        let accuracy = guide.split("## Accuracy").nth(1).unwrap_or_default();
        for row in accuracy.lines().filter(|line| line.starts_with("| `")) {
            let cells: Vec<_> = row.split('|').map(str::trim).collect();
            let function = cells[1].trim_matches('`');
            if cells.len() == 5 {
                for (kind, value) in [("f64", cells[2]), ("f32", cells[3])] {
                    let entry = report
                        .lines()
                        .find(|line| {
                            line.contains(&format!("\"function\": \"{function}\""))
                                && line.contains(&format!("\"type\": \"{kind}\""))
                        })
                        .unwrap();
                    assert!(entry.contains(&format!("\"worst\": {value}")));
                }
            }
        }
        let examples = include_str!("doc_examples.rs");
        for block in guide.split("```rust\n").skip(1) {
            let body = block.split("```").next().unwrap_or_default();
            let compact = |text: &str| {
                text.chars()
                    .filter(|c| !c.is_whitespace())
                    .collect::<String>()
                    .replace(",}", "}")
                    .replace(",]", "]")
                    .replace(",)", ")")
            };
            assert!(
                compact(examples).contains(&compact(body)),
                "{name}: example differs from test"
            );
        }
    }
}

// Given valid task inputs, when the guide example runs, then its mechanical property holds.
#[test]
fn solve_plane_frames_and_trusses_block_1() {
    use ricemath_frame::{
        Frame, Member, NodalLoad, Release, Support, frame_solve, member_end_forces, work_len,
    };
    let nodes = [[0.0_f64, 0.0], [2.0, 0.0]]; // m
    let members = [Member {
        start: 0,
        end: 1,
        e: 100.0,
        area: 2.0,
        inertia: 4.0,
        release: Release::Neither,
    }]; // kN/m², m², m⁴
    let supports = [Support {
        node: 0,
        fix: [true; 3],
        spring: [0.0; 3],
    }];
    let loads = [NodalLoad {
        node: 1,
        force: [0.0, -10.0, 0.0],
    }]; // kN, kN, kN·m
    let frame = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let mut work = [0.0; work_len(6)];
    let (mut disp, mut react, mut ends) = ([0.0; 6], [0.0; 6], [[0.0; 6]; 1]);
    frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
    member_end_forces(&frame, &disp, &mut ends).unwrap();
    println!("displacements [m, m, rad] per node: {disp:?}; reactions [kN, kN, kN·m]: {react:?}");
    println!("local member end forces [kN, kN, kN·m, kN, kN, kN·m]: {ends:?}");
    assert!((disp[4] + 1.0 / 15.0).abs() < 1e-12);
}

// Given valid task inputs, when the guide example runs, then its mechanical property holds.
#[test]
fn element_stiffness_and_end_releases_block_1() {
    use ricemath_frame::{
        Release, fef_uniform, frame_local_stiffness, released_fixed_end, released_local_stiffness,
    };
    let (e, area, inertia, l) = (100.0_f64, 2.0, 4.0, 2.0); // kN/m², m², m⁴, m
    let rigid = frame_local_stiffness(e, area, inertia, l).unwrap();
    let hinged = released_local_stiffness(e, area, inertia, l, Release::End).unwrap();
    let load = fef_uniform(-10.0, l).unwrap(); // kN/m
    let ends = released_fixed_end(l, load, Release::End).unwrap();
    println!("rigid stiffness: {rigid:?}; hinged stiffness: {hinged:?}");
    println!("released end forces [kN, kN, kN·m, kN, kN, kN·m]: {ends:?}");
    assert!(hinged[5].iter().all(|value| *value == 0.0));
    assert_eq!(ends[5], 0.0);
}

// Given valid task inputs, when the guide example runs, then its mechanical property holds.
#[test]
fn fixed_end_forces_from_member_loads_block_1() {
    use ricemath_frame::{MemberLoad, fef_axial_uniform, fef_uniform, local_load};
    let start = [0.0_f64, 0.0]; // m
    let end = [2.0, 0.0]; // m
    let [n, w] = local_load(0.0, -10.0, start, end).unwrap(); // kN/m of member length
    let transverse = fef_uniform(w, 2.0).unwrap();
    let axial = fef_axial_uniform(n, 2.0).unwrap();
    let fef = core::array::from_fn(|j| transverse[j] + axial[j]);
    let load = MemberLoad { member: 0, fef }; // pass in Frame.member_loads
    println!(
        "fixed-end forces [kN, kN, kN·m, kN, kN, kN·m]: {:?}",
        load.fef
    );
    assert!((load.fef[1] + load.fef[4] + w * 2.0).abs() < 1e-12);
}

// Given valid task inputs, when the guide example runs, then its mechanical property holds.
#[test]
fn beam_section_forces_and_deflection_block_1() {
    use ricemath_frame::{fef_uniform, section_deflection, section_forces};
    let (e, inertia, l, w) = (100.0_f64, 4.0, 2.0, -10.0); // kN/m², m⁴, m, kN/m
    let q = fef_uniform(w, l).unwrap(); // fixed-fixed beam, local end forces
    let d = [0.0; 6]; // local [u1, v1, theta1, u2, v2, theta2], m and rad
    let x = l / 2.0; // m from start
    let forces = section_forces(q, w, 0.0, l, x).unwrap();
    let displacement = section_deflection(d, e, inertia, w, l, x).unwrap();
    println!("[N, V, M] [kN, kN, kN·m]: {forces:?}; [u, v] [m]: {displacement:?}");
    assert_eq!(
        section_deflection(d, e, inertia, w, l, 0.0).unwrap(),
        [0.0; 2]
    );
    assert_eq!(
        section_deflection(d, e, inertia, w, l, l).unwrap(),
        [0.0; 2]
    );
}
