//! Integrity checks for the independent recheck's statement inventory and grade.
use std::collections::BTreeSet;

fn report() -> String {
    std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/sverif/report.md"
    ))
    .expect("verification report exists")
    .split("## Recheck 5 (FRAME-SVERIF-5-RECHECK-AFTER-THE-LAST-FIXES)")
    .nth(1)
    .expect("current recheck exists")
    .to_owned()
}

fn statement(id: &str) -> (usize, usize) {
    let (section, item) = id
        .trim()
        .strip_prefix('D')
        .unwrap()
        .split_once('.')
        .unwrap();
    (section.parse().unwrap(), item.parse().unwrap())
}

#[test]
fn every_original_statement_has_a_current_disposition() {
    // Given the original DOD, when the current table is read, then no statement is omitted.
    let original =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/sverif/dod.md"))
            .unwrap();
    let expected: BTreeSet<_> = original
        .lines()
        .filter_map(|line| line.strip_prefix("| D"))
        .map(|line| statement(&format!("D{}", line.split('|').next().unwrap())))
        .collect();
    let current = report();
    let table = current.split("### Current statement table").nth(1).unwrap();
    let mut actual = BTreeSet::new();
    for line in table.lines().filter(|line| line.starts_with("| D")) {
        for item in line.split('|').nth(1).unwrap().split(',') {
            let (first, last) = item.split_once('–').unwrap_or((item, item));
            let (section, start) = statement(first);
            let (last_section, end) = statement(last);
            assert_eq!(section, last_section);
            assert!(start <= end);
            for number in start..=end {
                assert!(actual.insert((section, number)), "duplicate statement");
            }
        }
    }
    assert!(!expected.is_empty());
    assert_eq!(actual, expected);
}

#[test]
fn last_line_matches_the_lowest_open_finding_grade() {
    // Given open findings, when the final grade is read, then it is their lowest grade.
    let current = report();
    let order = "ABCDF";
    let grades = current.lines().filter_map(|line| {
        line.strip_prefix("### ")?
            .split_once(": open (grade ")
            .map(|(_, tail)| tail.chars().next().unwrap())
    });
    let worst = grades
        .map(|grade| order.find(grade).expect("valid finding grade"))
        .max()
        .unwrap_or(0);
    let last = current.lines().last().unwrap();
    let fields: Vec<_> = last.split_whitespace().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], "SVERIF:");
    assert_eq!(fields[1], &order[worst..=worst]);
    assert_eq!(fields[2].len(), 10);
    assert_eq!(fields[3].len(), 40);
    assert!(fields[3].bytes().all(|byte| byte.is_ascii_hexdigit()));
}
