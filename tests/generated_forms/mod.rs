//! Names of generated forms, whose documentation follows the plain function.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub(super) fn names() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    fs::read_dir(folder)
        .unwrap()
        .flat_map(|entry| {
            let source = fs::read_to_string(entry.unwrap().path()).unwrap();
            source
                .lines()
                .filter_map(|line| line.strip_prefix("pub fn "))
                .filter_map(|rest| rest.split(['(', '<']).next())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}
