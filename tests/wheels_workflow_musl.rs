//! Text checks of .github/workflows/wheels.yml: the musllinux wheels hold musl objects.

fn workflow() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.github/workflows/wheels.yml"
    ))
    .expect("wheels.yml")
}

#[test]
fn maturin_step_gives_the_target_input() {
    let w = workflow();
    assert!(w.contains("target: ${{ matrix.linux && matrix.arch || '' }}"));
}

#[test]
fn before_script_builds_the_musl_target_in_a_subshell() {
    let w = workflow();
    let i = w.find("before-script-linux").expect("before script");
    let b = &w[i..];
    assert!(b.contains("rustup target add ${{ matrix.arch }}-unknown-linux-musl"));
    assert!(b.contains("-C target-feature=-crt-static"));
    assert!(b.contains("--target ${{ matrix.arch }}-unknown-linux-musl"));
    assert!(b.contains(
        "target/${{ matrix.arch }}-unknown-linux-musl/release/libricemath_frame_capi.so"
    ));
    assert!(b.contains("(\n"), "commands stay in a subshell");
}

#[test]
fn a_step_checks_the_needed_entries_of_the_musllinux_wheels() {
    let w = workflow();
    assert!(w.contains("readelf -d"));
    assert!(w.contains("libc\\.so\\.6|ld-linux"));
    assert!(w.contains("if: matrix.linux == 'musllinux_1_2'"));
    assert!(w.contains("done < <(find"), "no pipe into the while loop");
}
