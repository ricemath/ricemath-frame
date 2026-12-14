//! Offline contracts for C release archives and the publication boundary.

#[cfg(test)]
mod tests {
    const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
    const TARGETS: [&str; 5] = [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ];

    fn workflow() -> String {
        std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../.github/workflows/c-release.yml"
        ))
        .unwrap()
    }

    fn pinned_actions(text: &str) -> bool {
        let actions: Vec<_> = text
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                trimmed
                    .strip_prefix("- ")
                    .unwrap_or(trimmed)
                    .strip_prefix("uses:")
                    .map(str::trim)
            })
            .collect();
        !actions.is_empty()
            && actions.iter().all(|action| {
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
        let text = workflow();
        assert!(text.contains("    tags: ['v*', 'c-v*']\n"));
        assert!(text.contains("  workflow_dispatch:\n"));
        assert!(text.contains("permissions:\n  contents: read\n"));
        assert!(text.contains("      fail-fast: false\n"));
        for target in TARGETS {
            assert!(text.contains(&format!("target: {target}\n")), "{target}");
        }
        assert!(pinned_actions(&text));
        assert!(release_is_guarded(&text));
        for required in [
            "cargo build --locked --release --target",
            "capi/include/ricemath_frame.h",
            "LICENSE-MIT LICENSE-APACHE NOTICE",
            "libricemath_frame_capi.so",
            "libricemath_frame_capi.dylib",
            "libricemath_frame_capi.a",
            "ricemath_frame_capi.dll.lib",
            "ricemath_frame_capi.lib",
            "sha256sum --check SHA256SUMS.txt",
            "sha256sum --check archive.sha256",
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
    fn given_manual_release_or_missing_pin_when_checked_then_regressions_are_rejected() {
        let text = workflow();
        assert!(release_is_guarded(&text));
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
        let docs =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/c-api.md"))
                .unwrap();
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
}
