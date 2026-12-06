//! The fixture reader, the argument decoders and the replay helper, shared by every test file
//! (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O, X and P are written in the header of
//! each fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure of the arguments of the row (`a`, in the
//! layout of `PLAN.md`, section "Fixture layout"). The first argument of a function with a
//! vector or matrix result is the entry: [`at`] and [`at2`] pick it. The decoders turn the
//! other arguments into the arguments of the function: [`int`] (a count or an index),
//! [`release`] (a release code), [`truss`] and [`frame`] (a whole model, with the kind and
//! the entry of the row; [`pick`] chooses the displacement or the reaction). Examples:
//! `|a| frame_local_stiffness(a[1], a[2], a[3], a[4]).map(|k| common::at2(k, a[0]))`,
//! `|a| fef_point(a[1], a[2], a[3]).map(|v| common::at(v, a[0]))`.
//!
//! Every item here is reachable from [`replay`] (it checks the decoders on a fixed probe), so
//! a test file that calls it uses them all (no dead code in any test crate).

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_frame::{
    Bar, Error, Float, Frame, Member, MemberLoad, NodalLoad, Release, Support, Truss,
};

/// One data row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    /// The function name.
    pub(crate) function: String,
    /// The arguments, as `f64` (exact values of the type).
    pub(crate) args: Vec<f64>,
    /// `None`, or the expected error: `NoValue`, `Unstable` or `InvalidInput:<name>`.
    pub(crate) error: Option<String>,
    /// Route O: the oracle value (rounded to `f64`).
    pub(crate) o: f64,
    /// The scale of the bound.
    pub(crate) scale: f64,
    /// The tolerance factor of the bound.
    pub(crate) k: f64,
    /// Route X: the numpy or scipy float64 value, where the row has one.
    pub(crate) x: Option<f64>,
    /// Route P: `up`, `down` or `-`.
    pub(crate) mono: String,
    /// The group of the monotonic check.
    pub(crate) group: String,
}

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// The name of the fixture file of the type `T`.
pub(crate) fn file_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    }
}

/// Reads every data row of the fixture file of the type `T` (the `#` lines are the header).
pub(crate) fn rows<T: Float>() -> Vec<Row> {
    let name = file_of::<T>();
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\targs\terror\to\tscale\tk\tx\tmono\tgroup";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 9, "{name}: bad row {l:?}");
            let value = f[2] == "-";
            Row {
                function: f[0].to_string(),
                args: if f[1] == "-" {
                    Vec::new()
                } else {
                    f[1].split(',').map(num).collect()
                },
                error: (!value).then(|| f[2].to_string()),
                o: if value { num(f[3]) } else { f64::NAN },
                scale: if value { num(f[4]) } else { f64::NAN },
                k: if value { num(f[5]) } else { f64::NAN },
                x: opt(f[6]),
                mono: f[7].to_string(),
                group: f[8].to_string(),
            }
        })
        .collect()
}

/// A count or an index of the fixture arguments (a small non-negative integer value).
pub(crate) fn int<T: Float>(v: T) -> usize {
    let text = format!("{}", v.to_f64());
    text.parse()
        .unwrap_or_else(|e| panic!("not a count: {text}: {e}"))
}

/// The entry `index` of a vector result.
pub(crate) fn at<T: Float, const N: usize>(v: [T; N], index: T) -> T {
    v[int(index)]
}

/// The entry `index = row * M + column` of a matrix result.
pub(crate) fn at2<T: Float, const N: usize, const M: usize>(m: [[T; M]; N], index: T) -> T {
    let i = int(index);
    m[i / M][i % M]
}

/// The release of a code of the fixture files: 0 `Neither`, 1 `Start`, 2 `End`, 3 `Both`.
pub(crate) fn release<T: Float>(code: T) -> Release {
    match int(code) {
        0 => Release::Neither,
        1 => Release::Start,
        2 => Release::End,
        3 => Release::Both,
        c => panic!("no release code {c}"),
    }
}

/// Splits `a` into `counts.len()` groups of `count * width` values after the head `skip`.
fn groups<'a, T: Float>(
    a: &'a [T],
    skip: usize,
    counts: &[usize],
    widths: &[usize],
) -> Vec<&'a [T]> {
    let mut pos = skip;
    let mut out = Vec::new();
    for (c, w) in counts.iter().zip(widths) {
        out.push(&a[pos..pos + c * w]);
        pos += c * w;
    }
    out
}

fn node<T: Float>(p: &[T]) -> [T; 2] {
    [p[0], p[1]]
}

fn flag<T: Float>(v: T) -> bool {
    int(v) != 0
}

/// A decoded structure row: the kind (0 displacement, 1 reaction, 2 element result), the
/// entry, and the model data.
#[derive(Clone, Debug)]
pub(crate) struct Data<T> {
    /// The kind of the row.
    pub(crate) kind: usize,
    /// The entry (degree of freedom, bar, or `6 * member + component`).
    pub(crate) index: usize,
    /// The node coordinates.
    pub(crate) nodes: Vec<[T; 2]>,
    /// The bars (truss rows).
    pub(crate) bars: Vec<Bar<T>>,
    /// The members (frame rows).
    pub(crate) members: Vec<Member<T>>,
    /// The supports.
    pub(crate) supports: Vec<Support<T>>,
    /// The nodal loads.
    pub(crate) loads: Vec<NodalLoad<T>>,
    /// The member loads (frame rows).
    pub(crate) member_loads: Vec<MemberLoad<T>>,
}

impl<T: Float> Data<T> {
    /// The truss of a truss row.
    pub(crate) fn truss(&self) -> Truss<'_, T> {
        Truss {
            nodes: &self.nodes,
            bars: &self.bars,
            supports: &self.supports,
            loads: &self.loads,
        }
    }

    /// The frame of a frame row.
    pub(crate) fn frame(&self) -> Frame<'_, T> {
        Frame {
            nodes: &self.nodes,
            members: &self.members,
            supports: &self.supports,
            loads: &self.loads,
            member_loads: &self.member_loads,
        }
    }
}

/// Decodes a truss row: `kind, index, n_nodes, n_bars, n_supports, n_loads, nodes (x, y),
/// bars (start, end, e, area), supports (node, fix x, fix y, spring x, spring y), loads
/// (node, fx, fy)`.
pub(crate) fn truss<T: Float>(a: &[T]) -> Data<T> {
    let counts: Vec<usize> = a[2..6].iter().map(|&v| int(v)).collect();
    let g = groups(a, 6, &counts, &[2, 4, 5, 3]);
    Data {
        kind: int(a[0]),
        index: int(a[1]),
        nodes: g[0].chunks_exact(2).map(node).collect(),
        bars: g[1]
            .chunks_exact(4)
            .map(|b| Bar {
                start: int(b[0]),
                end: int(b[1]),
                e: b[2],
                area: b[3],
            })
            .collect(),
        members: Vec::new(),
        supports: g[2]
            .chunks_exact(5)
            .map(|s| Support {
                node: int(s[0]),
                fix: [flag(s[1]), flag(s[2]), false],
                spring: [s[3], s[4], T::ZERO],
            })
            .collect(),
        loads: g[3]
            .chunks_exact(3)
            .map(|l| NodalLoad {
                node: int(l[0]),
                force: [l[1], l[2], T::ZERO],
            })
            .collect(),
        member_loads: Vec::new(),
    }
}

/// Decodes a frame row: `kind, index, n_nodes, n_members, n_supports, n_loads,
/// n_member_loads, nodes (x, y), members (start, end, e, area, inertia, release code),
/// supports (node, fix x, fix y, fix r, spring x, spring y, spring r), loads (node, fx, fy,
/// mz), member loads (member, fef 0..6)`.
pub(crate) fn frame<T: Float>(a: &[T]) -> Data<T> {
    let counts: Vec<usize> = a[2..7].iter().map(|&v| int(v)).collect();
    let g = groups(a, 7, &counts, &[2, 6, 7, 4, 7]);
    Data {
        kind: int(a[0]),
        index: int(a[1]),
        nodes: g[0].chunks_exact(2).map(node).collect(),
        bars: Vec::new(),
        members: g[1]
            .chunks_exact(6)
            .map(|m| Member {
                start: int(m[0]),
                end: int(m[1]),
                e: m[2],
                area: m[3],
                inertia: m[4],
                release: release(m[5]),
            })
            .collect(),
        supports: g[2]
            .chunks_exact(7)
            .map(|s| Support {
                node: int(s[0]),
                fix: [flag(s[1]), flag(s[2]), flag(s[3])],
                spring: [s[4], s[5], s[6]],
            })
            .collect(),
        loads: g[3]
            .chunks_exact(4)
            .map(|l| NodalLoad {
                node: int(l[0]),
                force: [l[1], l[2], l[3]],
            })
            .collect(),
        member_loads: g[4]
            .chunks_exact(7)
            .map(|m| MemberLoad {
                member: int(m[0]),
                fef: [m[1], m[2], m[3], m[4], m[5], m[6]],
            })
            .collect(),
    }
}

/// The value of a solve row: `disp[index]` (kind 0) or `react[index]` (kind 1).
pub(crate) fn pick<T: Float>(d: &Data<T>, disp: &[T], react: &[T]) -> T {
    match d.kind {
        0 => disp[d.index],
        1 => react[d.index],
        k => panic!("not a solve row: kind {k}"),
    }
}

/// Checks the decoders on a fixed probe (this keeps every decoder in use in each test crate).
fn check_decoders<T: Float>() {
    let f = |v: &[f64]| -> Vec<T> { v.iter().map(|&x| T::from_f64(x)).collect() };
    let t = truss(&f(&[
        1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 0.0, 0.0, 4.0, 0.0, 0.0, 1.0, 2.0, 0.5, 0.0, 1.0, 0.0, 0.0,
        3.0, 1.0, 5.0, -2.0,
    ]));
    assert_eq!((t.kind, t.index, t.nodes.len(), t.bars.len()), (1, 2, 2, 1));
    assert!(t.supports[0].fix[0] && !t.supports[0].fix[1]);
    assert_eq!(t.truss().loads[0].node, 1);
    let disp = f(&[1.0, 2.0, 3.0]);
    assert_eq!(pick(&t, &disp, &disp).to_f64().to_bits(), 3.0_f64.to_bits());
    let fr = frame(&f(&[
        0.0, 1.0, 2.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 4.0, 0.0, 0.0, 1.0, 2.0, 0.5, 0.25, 3.0, 0.0,
        1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0,
    ]));
    assert_eq!(fr.members[0].release, Release::Both);
    assert_eq!(
        fr.frame().member_loads[0].fef[5].to_f64().to_bits(),
        6.0_f64.to_bits()
    );
    assert_eq!(
        pick(&fr, &disp, &disp).to_f64().to_bits(),
        2.0_f64.to_bits()
    );
    let m = [[T::ZERO, T::ONE], [T::TWO, T::HALF]];
    assert_eq!(at2(m, T::TWO).to_f64().to_bits(), 2.0_f64.to_bits());
    assert_eq!(
        at([T::ZERO, T::ONE], T::ONE).to_f64().to_bits(),
        1.0_f64.to_bits()
    );
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue`, `Unstable` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale + tiny` of its row (the bound
    /// is `k`).
    pub(crate) worst: f64,
}

impl Report {
    /// `(rows, error_rows, x_rows)`: the counts that a test compares with the fixture.
    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        (self.rows, self.error_rows, self.x_rows)
    }
}

/// `err <= bound`, false for NaN: the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

fn error_matches(want: &str, got: Result<f64, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name),
        None if want == "Unstable" => matches!(got, Err(Error::Unstable { .. })),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

/// Replays every row of `function` through `f(args)`, in the type `T`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`, `Unstable` `Error::Unstable`;
///   `InvalidInput:<name>` must give `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * (eps * scale + tiny)` (`tiny` the smallest normal
///   value of `T`).
/// - Route X: `|y - x| <= bound + |x - o|` where the row has an `x`.
/// - Route P, column `mono` (`up` or `down`): over the rows of one `group` in the order of
///   the file, no step against the direction larger than `2 * bound` (the larger bound of
///   the two rows).
pub(crate) fn replay<T: Float, F: Fn(&[T]) -> Result<T, Error>>(function: &str, f: F) -> Report {
    check_decoders::<T>();
    let file = file_of::<T>();
    let eps = T::EPSILON.to_f64();
    let tiny = T::MIN_POSITIVE.to_f64();
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: HashMap<String, (f64, f64)> = HashMap::new();
    for r in rows::<T>().iter().filter(|r| r.function == function) {
        report.rows += 1;
        let at = format!("{file} {function}{:?}", r.args);
        let a: Vec<T> = r.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = f(&a).map(Float::to_f64);
        if let Some(want) = &r.error {
            report.error_rows += 1;
            if !error_matches(want, got) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        let y = match got {
            Ok(y) => y,
            Err(err) => {
                failures.push(format!("{at}: expected {:e}, got the error {err:?}", r.o));
                continue;
            }
        };
        let unit = eps * r.scale + tiny;
        let bound = r.k * unit;
        report.worst = report.worst.max((y - r.o).abs() / unit);
        if !within((y - r.o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                r.o,
                (y - r.o).abs()
            ));
        }
        if let Some(x) = r.x {
            report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - r.o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, float64 {x:e}"));
            }
        }
        if r.mono != "-" {
            if let Some(&(py, pb)) = last.get(&r.group) {
                let step = if r.mono == "up" { y - py } else { py - y };
                if !within(-step, 2.0 * bound.max(pb)) {
                    failures.push(format!("{at}: route P: not {}: {py:e} then {y:e}", r.mono));
                }
            }
            last.insert(r.group.clone(), (y, bound));
        }
    }
    assert!(report.rows > 0, "{file}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{file} {function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}

#[cfg(test)]
mod validation_tests {
    use super::*;

    #[test]
    fn malformed_fixture_rows_fail_before_replay() {
        // Given a malformed fixture, when parsed, then validation must fail.
        for text in [
            "wrong header",
            "function\targs\terror\to\tscale\tk\tx\tmono\tgroup\nf\t-",
            "function\targs\terror\to\tscale\tk\tx\tmono\tgroup\nf\tbad\t-\t0\t1\t16\t-\t-\t-",
        ] {
            assert!(std::panic::catch_unwind(|| parse_rows(text, "probe")).is_err());
        }
    }

    #[test]
    fn malformed_decoders_fail() {
        // Given malformed arguments, when decoded, then validation must fail.
        assert!(std::panic::catch_unwind(|| truss::<f64>(&[])).is_err());
        assert!(std::panic::catch_unwind(|| frame::<f64>(&[0.0; 6])).is_err());
        assert!(std::panic::catch_unwind(|| release(4.0)).is_err());
        assert!(std::panic::catch_unwind(|| int(-1.0)).is_err());
        assert!(std::panic::catch_unwind(|| at([1.0], 1.0)).is_err());
        assert!(std::panic::catch_unwind(|| at2([[1.0]], 1.0)).is_err());
        assert!(std::panic::catch_unwind(|| at2::<f64, 1, 0>([[]], 0.0)).is_err());
    }
}
