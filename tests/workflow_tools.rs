//! Each workflow defines the `LIB_` names it uses and installs the programs it calls.
//! The workflows are read at run time: the unpacked crate has no `.github` folder, so the tests
//! print a message and pass there. When the folder is present, a missing or wrong file fails.

use std::collections::BTreeSet;
use std::path::PathBuf;

const FILES: [&str; 7] = [
    "c-release.yml",
    "cpan.yml",
    "maven.yml",
    "npm.yml",
    "nuget.yml",
    "release-ci.yml",
    "release.yml",
];

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("no .github/workflows folder in this copy of the package: test skipped");
        return None;
    }
    let mut all = Vec::new();
    for name in FILES.iter().chain(["wheels.yml"].iter()) {
        let text = std::fs::read_to_string(dir.join(name))
            .unwrap_or_else(|e| panic!("workflow {name} is unreadable: {e}"));
        all.push((name.to_string(), text));
    }
    Some(all)
}

/// Split a workflow into (job name, job text) pieces.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if !line.starts_with(' ') && !line.is_empty() {
            in_jobs = line.starts_with("jobs:");
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_head = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_head {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn code_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect()
}

fn lib_names(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(p) = line[i..].find("LIB_") {
        let start = i + p;
        let mut end = start + 4;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end] == b'_'
                || bytes[end].is_ascii_digit())
        {
            end += 1;
        }
        let boundary =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        if boundary && end > start + 4 {
            out.push(line[start..end].to_string());
        }
        i = end;
    }
    out
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let lines = code_lines(text);
    let mut defined = BTreeSet::new();
    let mut used = BTreeSet::new();
    for line in &lines {
        let t = line.trim_start();
        for name in lib_names(line) {
            if t.starts_with(&format!("{name}:"))
                || t.contains(&format!("{name}=")) && t.starts_with(&format!("echo \"{name}="))
            {
                defined.insert(name);
            } else {
                used.insert(name);
            }
        }
    }
    used.difference(&defined).cloned().collect()
}

fn calls(text: &str, program: &str) -> bool {
    code_lines(text).iter().any(|l| {
        let t = l
            .trim_start()
            .trim_start_matches("- ")
            .trim_start_matches("run: ");
        t.starts_with(&format!("{program} "))
            || ["; ", "&& ", "| ", "$(", "(", "\"", "= "]
                .iter()
                .any(|p| t.contains(&format!("{p}{program} ")))
    })
}

fn installs_before(text: &str, program: &str, needle: &str) -> bool {
    match (text.find(needle), text.find(program)) {
        (Some(i), Some(c)) => i < c || text[c..].starts_with("pytest -") && i < c,
        _ => false,
    }
}

fn problems(name: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for lib in undefined_lib_names(text) {
        found.push(format!("{name}: {lib} is used and not defined"));
    }
    for (job, body) in jobs(text) {
        if calls(&body, "cpanm") {
            let ok = installs_before(&body, "cpanm --", "install -y cpanminus")
                && body.contains("PERL5LIB=")
                && body.contains("GITHUB_ENV");
            if !ok {
                found.push(format!(
                    "{name}: job {job} calls cpanm without an earlier install and PERL5LIB"
                ));
            }
        }
        if code_lines(&body)
            .iter()
            .any(|l| l.contains("pytest -") || l.contains("-m pytest"))
        {
            let first_use = body
                .find("pytest -")
                .into_iter()
                .chain(body.find("-m pytest"))
                .min()
                .unwrap_or(0);
            let install = body.find("pip install").filter(|_| body.contains("pytest"));
            let installed = body
                .lines()
                .take_while(|_| true)
                .scan(0usize, |pos, l| {
                    let p = *pos;
                    *pos += l.len() + 1;
                    Some((p, l))
                })
                .any(|(p, l)| p < first_use && l.contains("pip install") && l.contains("pytest"));
            if install.is_none() || !installed {
                found.push(format!(
                    "{name}: job {job} runs pytest without an earlier install"
                ));
            }
        }
        if (calls(&body, "javac") || calls(&body, "java") || calls(&body, "mvn"))
            && !body.contains("actions/setup-java@")
        {
            found.push(format!(
                "{name}: job {job} uses Java without the setup-java step"
            ));
        }
    }
    found
}

#[test]
fn given_each_workflow_when_read_then_programs_and_names_are_defined() {
    let Some(all) = workflows() else { return };
    let mut found = Vec::new();
    for (name, text) in &all {
        found.extend(problems(name, text));
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn given_maven_when_read_then_it_has_no_machine_specific_java_names() {
    let Some(all) = workflows() else { return };
    let (_, text) = all
        .iter()
        .find(|(n, _)| n == "maven.yml")
        .expect("maven.yml");
    assert!(!text.contains("JAVA_HOME_"));
    assert!(!text.contains("JAVA_HOME*"));
    assert!(text.contains("java-version: '25'"));
    assert!(text.contains("distribution: temurin"));
}

#[test]
fn given_an_undefined_lib_name_when_checked_then_it_fails_and_names_it() {
    let text = "env:\n  LIB_A: 1\njobs:\n  x:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let found = problems("t.yml", text);
    assert_eq!(
        found,
        vec!["t.yml: LIB_B is used and not defined".to_string()]
    );
}

#[test]
fn given_cpanm_pytest_and_java_without_setup_when_checked_then_each_is_named() {
    let text = "jobs:\n  x:\n    steps:\n      - run: cpanm --notest Foo\n      - run: python -m pytest -q t.py\n      - run: javac A.java\n";
    let found = problems("t.yml", text);
    assert_eq!(found.len(), 3, "{found:#?}");
}
