//! Offline contracts for C release archives and the publication boundary.

mod outside_program;

use std::{fs, process::Command};

const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];
const LEVEL_TARGETS: [&str; 2] = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"];
const WORKFLOW: &str = include_str!("../../.github/workflows/c-release.yml");

fn pinned_actions(text: &str) -> bool {
    let actions: Vec<_> = text
        .lines()
        .filter_map(|line| line.split_once("uses:"))
        .collect();
    !actions.is_empty()
        && actions.iter().all(|(_, action)| {
            action.split_once('@').is_some_and(|(_, rest)| {
                rest.split_whitespace().next().is_some_and(|sha| {
                    sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
            })
        })
}

fn release_is_guarded(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let guards: Vec<_> = release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    guards == [RELEASE_GUARD]
        && release.contains("    needs: build\n")
        && release.contains("      contents: write\n")
        && !build.contains("gh release")
        && !build.contains("contents: write")
}

#[test]
fn given_workflow_when_checked_then_targets_pins_and_tag_only_release_are_present() {
    let text = WORKFLOW;
    assert!(text.contains("    tags: ['v*', 'c-v*']\n"));
    assert!(text.contains("  workflow_dispatch:\n"));
    assert!(text.contains("permissions:\n  contents: read\n"));
    assert!(text.contains("      fail-fast: false\n"));
    for target in TARGETS {
        assert!(text.contains(&format!("target: {target}\n")), "{target}");
    }
    assert!(pinned_actions(text));
    assert!(release_is_guarded(text));
    for required in [
        "cargo build --offline --locked --release --target",
        "LIB_CAPI_PACKAGE: ricemath-frame-capi",
        "LIB_CAPI_FILE: ricemath_frame_capi",
        "LIB_HEADER: ricemath_frame.h",
        "cp capi/include/\"$LIB_HEADER\"",
        "LICENSE-MIT LICENSE-APACHE NOTICE",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
    ] {
        assert!(text.contains(required), "missing {required}");
    }
}

#[test]
fn given_workflow_when_matrix_read_then_ten_entries_with_levels_and_no_fma_flags() {
    let matrix = WORKFLOW
        .split_once("        include:\n")
        .unwrap()
        .1
        .split_once("    runs-on:")
        .unwrap()
        .0;
    let entries: Vec<_> = matrix.split("          - target: ").skip(1).collect();
    assert_eq!(entries.len(), 10);
    let count = |level: &str| {
        entries
            .iter()
            .filter(|entry| entry.contains(&format!("level: {level}\n")))
            .count()
    };
    assert_eq!(count("baseline"), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(count(level), 2);
        for target in LEVEL_TARGETS {
            assert!(
                entries
                    .iter()
                    .any(|e| e.starts_with(target) && e.contains(&format!("level: {level}\n")))
            );
        }
    }
    assert!(WORKFLOW.contains("os: windows-11-arm\n"));
    assert!(WORKFLOW.contains("RUSTFLAGS=\"-C target-cpu=$LEVEL -C target-feature=-fma\""));
    assert!(!WORKFLOW.contains("target-cpu=native"));
    assert!(WORKFLOW.contains("-arch=$arch -host_arch=$arch"));
    assert!(WORKFLOW.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(WORKFLOW.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(WORKFLOW.contains("shopt -s nullglob"));
    assert!(WORKFLOW.contains("built and not run"));
    assert!(WORKFLOW.contains("python/tests/test_replay.py"));
    assert!(WORKFLOW.contains("RICEMATH_FRAME_LIB="));
    assert!(WORKFLOW.contains("RICEMATH_FRAME_RESULTS="));
    let docs = include_str!("../../docs/c-api.md");
    let table = docs.split_once("| Archive |").unwrap().1;
    let normal = table.find("`x86_64-unknown-linux-gnu`").unwrap();
    assert!(normal < table.find("x86-64-v3").unwrap());
    assert!(docs.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}

#[test]
fn given_manual_release_or_missing_pin_when_checked_then_regressions_are_rejected() {
    let text = WORKFLOW;
    assert!(release_is_guarded(text));
    for bad_guard in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
    ] {
        assert!(!release_is_guarded(&text.replace(RELEASE_GUARD, bad_guard)));
    }
    let unpinned = text.replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    );
    assert!(!pinned_actions(&unpinned));
}

#[test]
fn given_c_docs_when_read_then_prebuilt_names_targets_and_verification_are_documented() {
    let docs = include_str!("../../docs/c-api.md");
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-frame/releases",
        "ricemath-frame-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(docs.contains(required), "missing {required}");
    }
    for target in TARGETS {
        assert!(docs.contains(target), "missing {target}");
    }
}

#[cfg(unix)]
/// Write the ten archive files that the release check expects.
fn write_archives(root: &std::path::Path) -> std::io::Result<()> {
    for target in TARGETS {
        let extension = if target.ends_with("msvc") {
            "zip"
        } else {
            "tar.gz"
        };
        let archive = root.join("dist").join(format!(
            "ricemath-frame-capi-{}-{target}.{extension}",
            env!("CARGO_PKG_VERSION")
        ));
        fs::write(&archive, target)?;
    }
    for target in LEVEL_TARGETS {
        let extension = if target.ends_with("msvc") {
            "zip"
        } else {
            "tar.gz"
        };
        for level in ["x86-64-v3", "x86-64-v4"] {
            let name = format!(
                "ricemath-frame-capi-{}-{target}-{level}.{extension}",
                env!("CARGO_PKG_VERSION")
            );
            fs::write(root.join("dist").join(name), level)?;
        }
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn given_archives_when_release_validation_runs_then_versions_and_checksums_are_checked() {
    if !outside_program::program_starts("bash") {
        return;
    }
    let script = WORKFLOW
        .split_once("      - name: Check the tag, archive set and checksums\n")
        .unwrap()
        .1
        .lines()
        .skip_while(|line| line.trim() != "run: |")
        .skip(1)
        .take_while(|line| !line.starts_with("      - name:"))
        .map(|line| line.strip_prefix("          ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    let root = std::env::temp_dir().join(format!("c-release-check-{}", std::process::id()));
    fs::create_dir_all(root.join("capi")).unwrap();
    fs::create_dir_all(root.join("dist")).unwrap();
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::copy(repo.join("../Cargo.toml"), root.join("Cargo.toml")).unwrap();
    fs::copy(repo.join("Cargo.toml"), root.join("capi/Cargo.toml")).unwrap();
    write_archives(&root).unwrap();
    fs::write(root.join("dist/not-run-x.txt"), "note").unwrap();
    // Run validation only. Never execute a release command.
    let validate = |tag: &str| {
        Command::new("bash")
            .args(["-euo", "pipefail", "-c", &script])
            .env("GITHUB_REF_NAME", tag)
            .env("LIB_CAPI_PACKAGE", "ricemath-frame-capi")
            .current_dir(&root)
            .output()
            .unwrap()
    };
    for prefix in ["v", "c-v"] {
        let result = validate(&format!("{prefix}{}", env!("CARGO_PKG_VERSION")));
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let sums = root.join("dist/SHA256SUMS.txt");
        assert_eq!(fs::read_to_string(&sums).unwrap().lines().count(), 10);
        fs::remove_file(sums).unwrap();
    }
    assert!(!validate("v-invalid").status.success());
    let archive = root.join("dist").join(format!(
        "ricemath-frame-capi-{}-{}.tar.gz",
        env!("CARGO_PKG_VERSION"),
        TARGETS[0]
    ));
    fs::remove_file(archive).unwrap();
    assert!(
        !validate(&format!("v{}", env!("CARGO_PKG_VERSION")))
            .status
            .success()
    );
    fs::remove_dir_all(root).unwrap();
}
