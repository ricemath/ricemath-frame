//! Writes `tests/data/plain_api.txt`. Ignored by default; it is the only writer of the data.
//! Command: `cargo test --offline --test plain_api_gen -- --ignored`

mod plain_api_common;

#[test]
#[ignore = "writes tests/data/plain_api.txt; run it on purpose"]
fn write_plain_api_data() {
    let mut text = String::from(
        "# Pinned plain API: S public Rust signatures (file, signature), H C header functions, R result bits.\n\
         # Written by: cargo test --offline --test plain_api_gen -- --ignored\n\
         # Read by: tests/plain_api_unchanged.rs (never writes).\n",
    );
    for l in plain_api_common::current_lines() {
        assert_ne!(plain_api_common::function_name(&l).as_str(), "");
        text.push_str(&l);
        text.push('\n');
    }
    std::fs::write(
        plain_api_common::root().join("tests/data/plain_api.txt"),
        text,
    )
    .unwrap();
}
