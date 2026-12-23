//! Given/When/Then: docs/uncertainty-scope.md lists every public function of src/ with "in scope"
//! or "not in scope" and a reason.

#[path = "plain_api_common/scan.rs"]
mod scan;
use scan::{root, rust_signatures};

fn table_rows() -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(root().join("docs/uncertainty-scope.md")).unwrap();
    let mut in_table = false;
    let mut rows = Vec::new();
    for line in text.lines() {
        if line.starts_with("## Public functions") {
            in_table = true;
        } else if line.starts_with("## ") {
            in_table = false;
        } else if in_table && line.starts_with("| `") {
            rows.push(
                line.trim_matches('|')
                    .split('|')
                    .map(|c| c.trim().to_string())
                    .collect(),
            );
        }
    }
    rows
}

#[test]
fn every_public_function_is_in_the_table_with_scope_and_reason() {
    let rows = table_rows();
    let mut missing = Vec::new();
    for sig in rust_signatures() {
        let fields: Vec<&str> = sig.split('\t').collect();
        let after = fields[2].split("fn ").nth(1).unwrap();
        let name = &after[..after.find(['<', '(']).unwrap()];
        let file = fields[1];
        let hit = rows.iter().any(|r| {
            r.len() == 5
                && r[0] == format!("`{file}`")
                && r[1] == format!("`{name}`")
                && (r[2] == "in scope" || r[2] == "not in scope")
                && !r[3].is_empty()
        });
        if !hit {
            missing.push(format!("{file}::{name}"));
        }
    }
    assert!(
        missing.is_empty(),
        "not in docs/uncertainty-scope.md: {missing:?}"
    );
}

#[test]
fn a_function_in_scope_has_a_seam_entry_and_the_seam_table_has_a_result() {
    let rows = table_rows();
    for r in rows.iter().filter(|r| r[2] == "in scope") {
        assert!(!r[4].is_empty(), "no seam entry for {}", r[1]);
    }
    let text = std::fs::read_to_string(root().join("docs/uncertainty-scope.md")).unwrap();
    assert!(text.contains("| corner |") && text.contains("| jump |"));
}
