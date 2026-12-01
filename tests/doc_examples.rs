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
