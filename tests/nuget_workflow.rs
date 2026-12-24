//! Text checks of .github/workflows/nuget.yml and of the package metadata of csharp/src.

const WORKFLOW: &str = include_str!("../.github/workflows/nuget.yml");
const PROJECT: &str = include_str!("../csharp/src/RiceMath.Frame.csproj");
const CARGO: &str = include_str!("../Cargo.toml");

fn uses_lines() -> Vec<&'static str> {
    WORKFLOW
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
        .collect()
}

#[test]
fn only_a_v_tag_publishes() {
    assert!(WORKFLOW.contains("tags: ['v*']"));
    assert!(WORKFLOW.contains("workflow_dispatch:"));
    let publish = WORKFLOW
        .split("\n  publish:\n")
        .nth(1)
        .expect("publish job");
    assert!(
        publish
            .contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')")
    );
    assert!(publish.contains("environment: nuget"));
    assert!(publish.contains("NUGET_API_KEY is not set"));
    assert!(publish.contains("already on NuGet"));
    let before = WORKFLOW
        .split("\n  publish:\n")
        .next()
        .expect("jobs before publish");
    assert!(!before.contains("nuget push"));
}

#[test]
fn each_action_has_a_full_commit_id() {
    let lines = uses_lines();
    assert!(lines.len() >= 6);
    for line in lines {
        let spec = line.split("uses:").nth(1).expect("uses value").trim();
        let id = spec
            .split('@')
            .nth(1)
            .expect("a ref")
            .split_whitespace()
            .next()
            .expect("a ref");
        assert_eq!(id.len(), 40, "{line}");
        assert!(id.bytes().all(|b| b.is_ascii_hexdigit()), "{line}");
        assert!(!spec.starts_with("ricemath/"), "{line}");
    }
}

#[test]
fn the_package_has_every_platform_and_the_metadata() {
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(WORKFLOW.contains(&format!("rid: {rid}")), "{rid}");
    }
    assert!(!WORKFLOW.contains("win-arm64"));
    for field in [
        "<PackageId>RiceMath.Frame</PackageId>",
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>",
        "<PackageReadmeFile>README.md</PackageReadmeFile>",
        "<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>",
        "<RepositoryUrl>https://github.com/ricemath/ricemath-frame</RepositoryUrl>",
        "<GenerateDocumentationFile>true</GenerateDocumentationFile>",
    ] {
        assert!(PROJECT.contains(field), "{field}");
    }
    assert!(!PROJECT.contains("PackageReference"));
}

#[test]
fn the_package_version_is_the_cargo_version() {
    let cargo = CARGO
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .and_then(|v| v.strip_suffix('"'))
        .expect("Cargo.toml version");
    assert!(PROJECT.contains(&format!("<Version>{cargo}</Version>")));
}
