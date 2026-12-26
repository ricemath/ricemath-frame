//! Offline contract: `release-ci.yml` tests the core crate from the unpacked package.

const WORKFLOW: &str = include_str!("../../.github/workflows/release-ci.yml");
const TEMPLATE: &str = include_str!("../../docs/sources/ci-template/release-ci.yml");
const CROSS: &str = include_str!("../../.github/cross.toml");
const PATCH: &str = "patch.crates-io.ricemath-core.path=";

/// The text of one job: from its header line to the next job header or the end.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let header = format!("\n  {name}:\n");
    let start = text.find(&header).expect("job is present") + 1;
    let rest = &text[start..];
    let end = rest[header.len()..]
        .find("\n  ")
        .map_or(rest.len(), |_| {
            rest.lines()
                .skip(1)
                .scan(rest.lines().next().map_or(0, |l| l.len() + 1), |at, line| {
                    let here = *at;
                    *at += line.len() + 1;
                    Some((here, line))
                })
                .find(|(_, line)| {
                    line.starts_with("  ")
                        && !line.starts_with("   ")
                        && line.trim_end().ends_with(':')
                })
                .map_or(rest.len(), |(here, _)| here)
        });
    &rest[..end]
}

// Given the job native, when its steps are read, then the unpacked package is tested in release mode.
#[test]
fn native_job_tests_the_unpacked_package() {
    for text in [WORKFLOW, TEMPLATE] {
        let native = job(text, "native");
        assert!(native.contains("--workspace --exclude \"$LIB_CRATE\""));
        assert!(native.contains("cargo package --no-verify --allow-dirty --locked"));
        assert!(native.contains(PATCH));
        assert!(native.contains("exactly one .crate file"));
        assert!(native.contains("cygpath -u"));
        assert!(native.contains("cargo test --release --config"));
    }
}

// Given the job musl (Alpine), when its script is read, then it unpacks the package from the target folder.
#[test]
fn alpine_job_tests_the_unpacked_package() {
    for text in [WORKFLOW, TEMPLATE] {
        let alpine = job(text, "musl");
        assert!(alpine.contains("sh -eu -c"));
        assert!(alpine.contains("-e LIB_CRATE"));
        assert!(alpine.contains("--workspace --exclude \"$LIB_CRATE\""));
        assert!(alpine.contains("cargo package --no-verify --allow-dirty --locked"));
        assert!(alpine.contains("\"${CARGO_TARGET_DIR:-target}/package/$LIB_CRATE\"-*.crate"));
        assert!(alpine.contains("exactly one .crate file"));
        assert!(alpine.contains("cargo test --release --config"));
    }
}

// Given the job emulated, when its steps are read, then cross runs in the unpacked folder with the cross file.
#[test]
fn emulated_job_tests_the_unpacked_package() {
    for text in [WORKFLOW, TEMPLATE] {
        let emulated = job(text, "emulated");
        assert!(emulated.contains("cargo package --no-verify --allow-dirty --locked"));
        assert!(emulated.contains("exactly one .crate file"));
        assert!(emulated.contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\""));
        assert!(emulated.contains("cross test --release --target ${{ matrix.target }}"));
        assert!(!emulated.contains("cross test --release --locked"));
        for target in emulated
            .lines()
            .filter_map(|line| line.trim().strip_prefix("- "))
            .filter(|name| name.contains("-unknown-linux-"))
        {
            assert!(CROSS.contains(&format!("[target.{target}]")), "{target}");
        }
    }
}

// Given .github/cross.toml, when it is read, then s390x and powerpc64le use the native runner.
#[test]
fn cross_file_sets_the_native_runner() {
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = CROSS
            .split("[target.")
            .find(|part| part.starts_with(target))
            .expect("table");
        assert!(table.contains("runner = \"native\""), "{target}");
    }
}
