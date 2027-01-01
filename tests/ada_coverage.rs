//! Given the C header, when the Ada sources are read, then each plain function of the header
//! has an Ada function or an exception with a reason.

use std::fs;

/// C names without a function of the same name in `ada/src/`. Each has a reason.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "error_kind",
        "Ada has the Status_Kind type; no function is needed",
    ),
    (
        "error_kind_name",
        "Ada has the Status_Kind type; no function is needed",
    ),
    ("version", "Ada has the constant Ricemath_Frame.Version"),
    ("truss_check", "Ada has Check in Ricemath_Frame.Model"),
    ("frame_check", "Ada has Check in Ricemath_Frame.Model"),
];

fn c_names(header: &str) -> Vec<String> {
    let mut names: Vec<String> = header
        .split("rm_frame_")
        .skip(1)
        .filter_map(|rest| {
            let end = rest.find('(')?;
            let name = &rest[..end];
            let ok = !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
            ok.then(|| name.to_string())
        })
        // The forms of this language come with its own task; only a known plain name is excepted.
        .filter(|n| {
            !["_ratio", "_i64"].iter().any(|suffix| {
                n.strip_suffix(suffix)
                    .is_some_and(|base| header.contains(&format!("rm_frame_{base}(")))
            })
        })
        .filter(|n| !n.ends_with("_f32") && !n.ends_with("_u") && !n.ends_with("_propagate"))
        .collect();
    names.sort();
    names.dedup();
    names
}

fn missing(header: &str, ada_text: &str) -> Vec<String> {
    let ada = ada_text.to_lowercase();
    c_names(header)
        .into_iter()
        .filter(|n| !EXCEPTIONS.iter().any(|(e, _)| e == n))
        .filter(|n| {
            let short = n.strip_prefix("frame3d_").unwrap_or(n);
            ![n.as_str(), short].iter().any(|c| {
                ["function ", "procedure "].iter().any(|kw| {
                    ada.match_indices(&format!("{kw}{c}")).any(|(i, m)| {
                        !ada[i + m.len()..]
                            .starts_with(|ch: char| ch.is_ascii_alphanumeric() || ch == '_')
                    })
                })
            })
        })
        .collect()
}

fn ada_sources() -> String {
    let mut text = String::new();
    let mut files: Vec<_> = fs::read_dir("ada/src")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "ads"))
        .collect();
    files.sort();
    for f in files {
        text.push_str(&fs::read_to_string(f).unwrap());
    }
    text
}

#[test]
fn every_c_function_is_in_ada() {
    let header = fs::read_to_string("capi/include/ricemath_frame.h").unwrap();
    let gone = missing(&header, &ada_sources());
    assert!(gone.is_empty(), "functions not in ada/src: {gone:?}");
}

#[test]
fn a_copy_without_truss_solve_imposed_fails_and_names_it() {
    let header = fs::read_to_string("capi/include/ricemath_frame.h").unwrap();
    let copy = ada_sources().replace("Truss_Solve_Imposed", "Other_Name");
    assert_eq!(missing(&header, &copy), ["truss_solve_imposed"]);
}

#[test]
fn each_exception_has_a_reason() {
    assert!(
        EXCEPTIONS
            .iter()
            .all(|(_, why)| why.len() > 10 && !why.contains("not written"))
    );
}
