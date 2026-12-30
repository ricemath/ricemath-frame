//! Given/When/Then: the plain calls (signatures, C header, result bits) stay as pinned in
//! `tests/data/plain_api.txt`. A new function is allowed. The test never writes the data; to write it
//! again run `cargo test --offline --test plain_api_gen -- --ignored`.

mod plain_api_common;
use std::collections::HashSet;

fn pinned() -> Vec<String> {
    let text =
        std::fs::read_to_string(plain_api_common::root().join("tests/data/plain_api.txt")).unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// Names of the pinned lines that are missing now.
fn broken(pinned: &[String], current: &[String]) -> Vec<String> {
    let now: HashSet<&String> = current.iter().collect();
    let mut names: Vec<String> = pinned
        .iter()
        .filter(|l| !now.contains(l))
        .map(|l| plain_api_common::function_name(l))
        .collect();
    names.sort();
    names.dedup();
    names
}

#[test]
fn plain_calls_are_as_pinned() {
    let bad = broken(&pinned(), &plain_api_common::current_lines());
    assert_eq!(bad, Vec::<String>::new(), "plain API changed or missing");
}

#[test]
fn pin_covers_all_kinds_and_both_float_types() {
    let p = pinned();
    for tag in ["S\t", "H\t", "R\t"] {
        assert!(
            p.iter().any(|l| l.starts_with(tag)),
            "no {tag:?} line pinned"
        );
    }
    for ty in ["\tf64\t", "\tf32\t"] {
        assert!(p.iter().any(|l| l.starts_with("R\t") && l.contains(ty)));
    }
    // At least 3 normal points for each pinned scalar function.
    let mut names: Vec<String> = p
        .iter()
        .filter(|l| l.starts_with("R\t"))
        .map(|l| plain_api_common::function_name(l))
        .collect();
    names.sort();
    names.dedup();
    for n in names {
        let c = p
            .iter()
            .filter(|l| l.starts_with(&format!("R\t{n}\tf64\t")))
            .count();
        assert!(c >= 3, "{n} has {c} points");
    }
}

#[test]
fn changed_signature_result_or_missing_function_is_named() {
    let mut now = plain_api_common::current_lines();
    let p = pinned();
    // A changed result bit and a changed signature and a missing header function.
    let r = now
        .iter()
        .position(|l| l.starts_with("R\tfef_point\tf64\t0"))
        .unwrap();
    now[r].push('0');
    let s = now
        .iter()
        .position(|l| l.contains("pub fn fef_couple<"))
        .unwrap();
    now[s] = now[s].replace("l: T", "l: f64");
    let h = now
        .iter()
        .position(|l| l.contains("rm_frame_fef_uniform("))
        .unwrap();
    now.remove(h);
    let bad = broken(&p, &now);
    assert!(bad.iter().any(|n| n == "fef_point"), "{bad:?}");
    assert!(bad.iter().any(|n| n.starts_with("fef_couple ")), "{bad:?}");
    assert!(bad.iter().any(|n| n == "rm_frame_fef_uniform"), "{bad:?}");
}

#[test]
fn a_new_function_is_allowed() {
    let mut now = plain_api_common::current_lines();
    now.push("S\tsrc/new.rs\tpub fn brand_new(x: f64) -> f64".to_string());
    assert_eq!(broken(&pinned(), &now), Vec::<String>::new());
}

/// Each Cargo.toml that names libm fixes its version, so that the result bits do not move.
#[test]
fn the_version_of_libm_is_exact() {
    let root = plain_api_common::root();
    let mut found = 0;
    for folder in ["", "capi", "wasm", "python", "excel-xll", "go", "ada"] {
        let Ok(text) = std::fs::read_to_string(root.join(folder).join("Cargo.toml")) else {
            continue;
        };
        for line in text.lines().filter(|l| l.trim_start().starts_with("libm")) {
            if line.contains('=') && !line.contains("libm-") {
                assert!(line.contains("\"=0.2.16\""), "{folder}/Cargo.toml: {line}");
                found += 1;
            }
        }
    }
    assert!(found >= 1, "no libm line was found");
}
