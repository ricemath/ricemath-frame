//! Text checks of .github/workflows/cpan.yml: every job that calls cpanm installs cpanminus
//! and writes PERL5LIB to `GITHUB_ENV`, so modules installed in ~/perl5 are found.
//!
//! The file is read at run time. The crates.io package does not ship `.github/`, so a
//! packaged copy has no workflow to check and the test then returns without checking.

/// Returns the workflow text, or None when the packaged crate has no `.github/` folder.
fn workflow() -> Option<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/workflows/cpan.yml");
    std::fs::read_to_string(path).ok()
}

/// Splits the `jobs:` section into (job name, text of that job).
fn jobs(workflow: &str) -> Vec<(&str, &str)> {
    let start = workflow
        .find("\njobs:\n")
        .expect("workflow has a jobs section")
        + "\njobs:\n".len();
    let body = &workflow[start..];
    let mut heads: Vec<(usize, &str)> = Vec::new();
    let mut offset = 0;
    for line in body.split_inclusive('\n') {
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            heads.push((offset, line.trim().trim_end_matches(':')));
        }
        offset += line.len();
    }
    heads
        .iter()
        .enumerate()
        .map(|(i, (pos, name))| {
            let end = heads.get(i + 1).map_or(body.len(), |h| h.0);
            (*name, &body[*pos..end])
        })
        .collect()
}

fn writes_path_setup(job: &str) -> bool {
    job.contains("sudo apt-get install -y cpanminus")
        && job.contains("echo \"PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"")
}

#[test]
fn every_job_that_calls_cpanm_installs_cpanminus_and_sets_perl5lib() {
    let Some(workflow) = workflow() else {
        eprintln!("skipped: no .github/workflows/cpan.yml in this (packaged) copy");
        return;
    };
    let found = jobs(&workflow);
    assert!(!found.is_empty(), "no jobs found in cpan.yml");
    let mut checked = 0;
    for (name, job) in found {
        if job.contains("cpanm ") {
            checked += 1;
            assert!(
                writes_path_setup(job),
                "job `{name}` calls cpanm but does not install cpanminus and write PERL5LIB to GITHUB_ENV"
            );
            let install = job.find("cpanminus").unwrap();
            let call = job.find("run: cpanm").expect("a step runs cpanm");
            assert!(
                install < call,
                "job `{name}` runs cpanm before the setup step"
            );
        }
    }
    assert!(
        checked >= 1,
        "no job calls cpanm; the test would prove nothing"
    );
}
