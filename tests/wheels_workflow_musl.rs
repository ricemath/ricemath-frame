//! Text checks of .github/workflows/wheels.yml: the musllinux wheels build and run in a musllinux image.

fn workflow() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.github/workflows/wheels.yml"
    ))
    .expect("wheels.yml")
}

#[test]
fn the_matrix_holds_both_musllinux_images() {
    let w = workflow();
    assert!(w.contains("quay.io/pypa/musllinux_1_2_x86_64"));
    assert!(w.contains("quay.io/pypa/musllinux_1_2_aarch64"));
}

#[test]
fn the_musllinux_build_links_the_c_library_dynamically_against_musl() {
    let w = workflow();
    assert!(w.contains("rustflags: \"-C target-feature=-crt-static\""));
    assert!(w.contains("IMAGE_RUSTFLAGS: ${{ matrix.rustflags }}"));
    assert!(w.contains("export RUSTFLAGS=\"$IMAGE_RUSTFLAGS\""));
}

#[test]
fn the_image_step_builds_the_c_library_and_replays_the_fixtures_in_the_image() {
    let w = workflow();
    assert!(w.contains("cargo build --locked --release -p \"$LIB_CAPI_PACKAGE\""));
    assert!(w.contains("python/pyrmathframe/_lib/"));
    assert!(w.contains("test_replay.py"));
    assert!(w.contains("test_bdd_pyo3_wheel.py"));
    assert!(w.contains("LIB_REPLAY_EXAMPLE: fixture_results"));
    assert!(!w.contains("catalog"), "no step names the pilot feature");
}
