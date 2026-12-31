//! Runnable README examples and documentation acceptance checks.

mod generated_forms;

/// Examples of README.md: each one runs here and prints into a buffer.
mod readme_examples {
    use core::cell::RefCell;

    thread_local! { static OUT: RefCell<String> = const { RefCell::new(String::new()) }; }

    // The examples call println!. This macro keeps the printed text, so a test can compare it.
    macro_rules! println {
        ($($t:tt)*) => {
            OUT.with(|o| {
                o.borrow_mut().push_str(&format!($($t)*));
                o.borrow_mut().push('\n');
            })
        };
    }

    fn compact(text: &str) -> String {
        // A comma before a closing bracket is a style choice of the formatter: drop it.
        let flat: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        flat.replace(",}", "}")
            .replace(",]", "]")
            .replace(",)", ")")
    }

    // Returns the code and the printed text of one example block of README.md.
    fn example(section: &str, which: usize) -> (String, String) {
        let readme = include_str!("../README.md");
        let part = if section == "## Quick start" {
            readme
                .split("## Quick start\n")
                .nth(1)
                .unwrap_or_default()
                .split("\n## ")
                .next()
        } else {
            readme
                .split(&format!("### `{section}`\n"))
                .nth(1)
                .and_then(|rest| rest.split("\n## ").next())
        }
        .unwrap_or_default();
        let part = part.split("- **Example:**").nth(1).unwrap_or(part);
        let block = part.split("```rust\n").nth(which + 1).unwrap_or_default();
        let (code, rest) = block.split_once("```").unwrap_or_default();
        let printed = rest
            .split("```text\n")
            .nth(1)
            .and_then(|t| t.split("```").next());
        (code.to_string(), printed.unwrap_or_default().to_string())
    }

    // Given a README example, when the code of this file runs, then the code is the README code and it prints the README text.
    fn check(section: &str, which: usize) {
        let (code, printed) = example(section, which);
        assert!(
            compact(include_str!("doc_examples.rs")).contains(&compact(&code)),
            "{section}: the example of README.md differs from the tested copy"
        );
        assert!(
            !printed.is_empty(),
            "{section}: no printed result in README.md"
        );
        OUT.with(|o| assert_eq!(*o.borrow(), printed, "{section}: printed result differs"));
    }

    // Given the README example of quick_start, when it runs, then it prints the text after it.
    #[test]
    fn example_quick_start() {
        use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame_solve, work_len};

        fn main() {
            // A cantilever: one beam, fixed at node 0,
            // with a downward load at node 1.
            let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
            let members = [Member {
                start: 0,
                end: 1,
                e: 100.0,
                area: 2.0,
                inertia: 4.0,
                release: Release::Neither,
            }];
            let supports = [Support {
                node: 0,
                fix: [true; 3],
                spring: [0.0; 3],
            }];
            let loads = [NodalLoad {
                node: 1,
                force: [0.0, -10.0, 0.0],
            }];
            let frame = Frame {
                nodes: &nodes,
                members: &members,
                supports: &supports,
                loads: &loads,
                member_loads: &[],
            };
            let mut work = [0.0; work_len(6)];
            let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
            match frame_solve(&frame, &mut work, &mut disp, &mut react) {
                Ok(()) => println!(
                    "tip moves {:.4} right, {:.4} up, turns {:.4}",
                    disp[3], disp[4], disp[5]
                ),
                Err(error) => println!("error: {error:?}"),
            }
        }
        main();
        check("## Quick start", 0);
    }

    // Given the README example of quick_start_error, when it runs, then it prints the text after it.
    #[test]
    fn example_quick_start_error() {
        use ricemath_frame::{Frame, Member, NodalLoad, Release, frame_solve, work_len};

        fn main() {
            // The same beam with no support: it is a mechanism,
            // so there is no answer.
            let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
            let members = [Member {
                start: 0,
                end: 1,
                e: 100.0,
                area: 2.0,
                inertia: 4.0,
                release: Release::Neither,
            }];
            let loads = [NodalLoad {
                node: 1,
                force: [0.0, -10.0, 0.0],
            }];
            let frame = Frame {
                nodes: &nodes,
                members: &members,
                supports: &[],
                loads: &loads,
                member_loads: &[],
            };
            let mut work = [0.0; work_len(6)];
            let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
            match frame_solve(&frame, &mut work, &mut disp, &mut react) {
                Ok(()) => println!("solved"),
                Err(error) => println!("error: {error:?}"),
            }
        }
        main();
        check("## Quick start", 1);
    }

    // Given the README example of work_len, when it runs, then it prints the text after it.
    #[test]
    fn example_work_len() {
        use ricemath_frame::work_len;
        println!("{}", work_len(6));
        check("work_len", 0);
    }

    // Given the README example of frame_local_stiffness, when it runs, then it prints the text after it.
    #[test]
    fn example_frame_local_stiffness() {
        use ricemath_frame::frame_local_stiffness;
        let k = frame_local_stiffness(200e6_f64, 0.01, 8e-5, 4.0).unwrap();
        println!(
            "axial {:.1}, shear {:.1}, turn {:.1}",
            k[0][0], k[1][1], k[2][2]
        );
        check("frame_local_stiffness", 0);
    }

    // Given the README example of frame_global_stiffness, when it runs, then it prints the text after it.
    #[test]
    fn example_frame_global_stiffness() {
        use ricemath_frame::frame_global_stiffness;
        let k = frame_global_stiffness(200e6_f64, 0.01, 8e-5, [0.0, 0.0], [3.0, 4.0]).unwrap();
        println!("{:.1} {:.1} {:.1}", k[0][0], k[0][1], k[1][1]);
        check("frame_global_stiffness", 0);
    }

    // Given the README example of truss_global_stiffness, when it runs, then it prints the text after it.
    #[test]
    fn example_truss_global_stiffness() {
        use ricemath_frame::truss_global_stiffness;
        let k = truss_global_stiffness(200e6_f64, 0.002, [0.0, 0.0], [3.0, 4.0]).unwrap();
        println!("{:.1} {:.1} {:.1}", k[0][0], k[0][1], k[1][1]);
        check("truss_global_stiffness", 0);
    }

    // Given the README example of released_local_stiffness, when it runs, then it prints the text after it.
    #[test]
    fn example_released_local_stiffness() {
        use ricemath_frame::{Release, released_local_stiffness};
        let k = released_local_stiffness(200e6_f64, 0.01, 8e-5, 4.0, Release::Start).unwrap();
        println!("{:.1} {:.1}", k[1][1], k[2][2]);
        check("released_local_stiffness", 0);
    }

    // Given the README example of fef_uniform, when it runs, then it prints the text after it.
    #[test]
    fn example_fef_uniform() {
        use ricemath_frame::fef_uniform;
        println!("{:.3?}", fef_uniform(-10.0_f64, 6.0).unwrap());
        check("fef_uniform", 0);
    }

    // Given the README example of fef_partial_uniform, when it runs, then it prints the text after it.
    #[test]
    fn example_fef_partial_uniform() {
        use ricemath_frame::fef_partial_uniform;
        println!(
            "{:.3?}",
            fef_partial_uniform(-10.0_f64, 1.0, 3.0, 6.0).unwrap()
        );
        check("fef_partial_uniform", 0);
    }

    // Given the README example of fef_point, when it runs, then it prints the text after it.
    #[test]
    fn example_fef_point() {
        use ricemath_frame::fef_point;
        println!("{:.3?}", fef_point(-20.0_f64, 2.0, 6.0).unwrap());
        check("fef_point", 0);
    }

    // Given the README example of fef_couple, when it runs, then it prints the text after it.
    #[test]
    fn example_fef_couple() {
        use ricemath_frame::fef_couple;
        println!("{:.3?}", fef_couple(15.0_f64, 2.0, 6.0).unwrap());
        check("fef_couple", 0);
    }

    // Given the README example of fef_linear, when it runs, then it prints the text after it.
    #[test]
    fn example_fef_linear() {
        use ricemath_frame::fef_linear;
        println!("{:.3?}", fef_linear(0.0_f64, -10.0, 0.0, 6.0, 6.0).unwrap());
        check("fef_linear", 0);
    }

    // Given the README example of fef_axial_uniform, when it runs, then it prints the text after it.
    #[test]
    fn example_fef_axial_uniform() {
        use ricemath_frame::fef_axial_uniform;
        println!("{:.3?}", fef_axial_uniform(2.0_f64, 6.0).unwrap());
        check("fef_axial_uniform", 0);
    }

    // Given the README example of fef_axial_point, when it runs, then it prints the text after it.
    #[test]
    fn example_fef_axial_point() {
        use ricemath_frame::fef_axial_point;
        println!("{:.3?}", fef_axial_point(12.0_f64, 2.0, 6.0).unwrap());
        check("fef_axial_point", 0);
    }

    // Given the README example of fef_thermal, when it runs, then it prints the text after it.
    #[test]
    fn example_fef_thermal() {
        use ricemath_frame::fef_thermal;
        let fef = fef_thermal(200e6_f64, 0.01, 8e-5, 1.2e-5, 20.0, 0.0, 0.3).unwrap();
        println!("{:.3?}", fef);
        check("fef_thermal", 0);
    }

    // Given the README example of released_fixed_end, when it runs, then it prints the text after it.
    #[test]
    fn example_released_fixed_end() {
        use ricemath_frame::{Release, fef_uniform, released_fixed_end};
        let fef = fef_uniform(-10.0_f64, 6.0).unwrap();
        println!(
            "{:.3?}",
            released_fixed_end(6.0, fef, Release::Start).unwrap()
        );
        check("released_fixed_end", 0);
    }

    // Given the README example of local_load, when it runs, then it prints the text after it.
    #[test]
    fn example_local_load() {
        use ricemath_frame::local_load;
        println!(
            "{:.3?}",
            local_load(0.0_f64, -10.0, [0.0, 0.0], [4.0, 3.0]).unwrap()
        );
        check("local_load", 0);
    }

    // Given the README example of projected_load, when it runs, then it prints the text after it.
    #[test]
    fn example_projected_load() {
        use ricemath_frame::projected_load;
        println!(
            "{:.3?}",
            projected_load(-1.5_f64, [0.0, 0.0], [4.0, 3.0]).unwrap()
        );
        check("projected_load", 0);
    }

    // Given the README example of truss_solve, when it runs, then it prints the text after it.
    #[test]
    fn example_truss_solve() {
        use ricemath_frame::{Bar, NodalLoad, Support, Truss, truss_solve, work_len};
        let nodes = [[0.0_f64, 0.0], [4.0, 0.0], [2.0, 3.0]];
        let bars = [
            Bar {
                start: 0,
                end: 1,
                e: 100.0,
                area: 2.0,
            },
            Bar {
                start: 0,
                end: 2,
                e: 100.0,
                area: 2.0,
            },
            Bar {
                start: 1,
                end: 2,
                e: 100.0,
                area: 2.0,
            },
        ];
        let supports = [
            Support {
                node: 0,
                fix: [true, true, false],
                spring: [0.0; 3],
            },
            Support {
                node: 1,
                fix: [false, true, false],
                spring: [0.0; 3],
            },
        ];
        let loads = [NodalLoad {
            node: 2,
            force: [0.0, -10.0, 0.0],
        }];
        let truss = Truss {
            nodes: &nodes,
            bars: &bars,
            supports: &supports,
            loads: &loads,
        };
        let mut work = [0.0; work_len(6)];
        let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
        truss_solve(&truss, &mut work, &mut disp, &mut react).unwrap();
        println!("disp {:.4?}", disp);
        println!("react {:.4?}", react);
        check("truss_solve", 0);
    }

    // Given the README example of bar_forces, when it runs, then it prints the text after it.
    #[test]
    fn example_bar_forces() {
        use ricemath_frame::{Bar, NodalLoad, Support, Truss, bar_forces, truss_solve, work_len};
        let nodes = [[0.0_f64, 0.0], [4.0, 0.0], [2.0, 3.0]];
        let bars = [
            Bar {
                start: 0,
                end: 1,
                e: 100.0,
                area: 2.0,
            },
            Bar {
                start: 0,
                end: 2,
                e: 100.0,
                area: 2.0,
            },
            Bar {
                start: 1,
                end: 2,
                e: 100.0,
                area: 2.0,
            },
        ];
        let supports = [
            Support {
                node: 0,
                fix: [true, true, false],
                spring: [0.0; 3],
            },
            Support {
                node: 1,
                fix: [false, true, false],
                spring: [0.0; 3],
            },
        ];
        let loads = [NodalLoad {
            node: 2,
            force: [0.0, -10.0, 0.0],
        }];
        let truss = Truss {
            nodes: &nodes,
            bars: &bars,
            supports: &supports,
            loads: &loads,
        };
        let mut work = [0.0; work_len(6)];
        let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
        truss_solve(&truss, &mut work, &mut disp, &mut react).unwrap();
        let mut forces = [0.0; 3];
        bar_forces(&truss, &disp, &mut forces).unwrap();
        println!("{:.3?}", forces);
        check("bar_forces", 0);
    }

    // Given the README example of frame_solve, when it runs, then it prints the text after it.
    #[test]
    fn example_frame_solve() {
        use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame_solve, work_len};
        let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
        let members = [Member {
            start: 0,
            end: 1,
            e: 100.0,
            area: 2.0,
            inertia: 4.0,
            release: Release::Neither,
        }];
        let supports = [Support {
            node: 0,
            fix: [true; 3],
            spring: [0.0; 3],
        }];
        let loads = [NodalLoad {
            node: 1,
            force: [0.0, -10.0, 0.0],
        }];
        let frame = Frame {
            nodes: &nodes,
            members: &members,
            supports: &supports,
            loads: &loads,
            member_loads: &[],
        };
        let mut work = [0.0; work_len(6)];
        let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
        frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
        println!("disp {:.4?}", disp);
        println!("react {:.4?}", react);
        check("frame_solve", 0);
    }

    // Given the README example of member_end_forces, when it runs, then it prints the text after it.
    #[test]
    fn example_member_end_forces() {
        use ricemath_frame::{
            Frame, Member, NodalLoad, Release, Support, frame_solve, member_end_forces, work_len,
        };
        let nodes = [[0.0_f64, 0.0], [2.0, 0.0]];
        let members = [Member {
            start: 0,
            end: 1,
            e: 100.0,
            area: 2.0,
            inertia: 4.0,
            release: Release::Neither,
        }];
        let supports = [Support {
            node: 0,
            fix: [true; 3],
            spring: [0.0; 3],
        }];
        let loads = [NodalLoad {
            node: 1,
            force: [0.0, -10.0, 0.0],
        }];
        let frame = Frame {
            nodes: &nodes,
            members: &members,
            supports: &supports,
            loads: &loads,
            member_loads: &[],
        };
        let mut work = [0.0; work_len(6)];
        let (mut disp, mut react) = ([0.0; 6], [0.0; 6]);
        frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
        let mut out = [[0.0; 6]; 1];
        member_end_forces(&frame, &disp, &mut out).unwrap();
        println!("{:.3?}", out[0]);
        check("member_end_forces", 0);
    }

    // Given the README example of section_forces, when it runs, then it prints the text after it.
    #[test]
    fn example_section_forces() {
        use ricemath_frame::section_forces;
        let q = [0.0_f64, 10.0, 20.0, 0.0, -10.0, 0.0];
        println!("{:.3?}", section_forces(q, 0.0, 0.0, 2.0, 1.0).unwrap());
        check("section_forces", 0);
    }

    // Given the README example of section_deflection, when it runs, then it prints the text after it.
    #[test]
    fn example_section_deflection() {
        use ricemath_frame::section_deflection;
        let d = [0.0_f64, 0.0, 0.0, 0.0, -0.0667, -0.05];
        println!(
            "{:.4?}",
            section_deflection(d, 100.0, 4.0, 0.0, 2.0, 1.0).unwrap()
        );
        check("section_deflection", 0);
    }
}

// Given root exports, when reading the index, then every exported free function has a row.
#[test]
fn readme_indexes_root_functions() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    let generated = generated_forms::names();
    for export in root.split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let names = statement.rsplit('{').next().unwrap_or_default();
        for name in names.trim_end_matches('}').split(',').map(str::trim) {
            let name = name.rsplit("::").next().unwrap_or_default();
            // Generated forms inherit the documentation of their plain function.
            if generated.contains(name) {
                continue;
            }
            if name.starts_with(char::is_lowercase) {
                assert!(
                    readme.contains(&format!("- [`{name}`](#{name}): returns ")),
                    "missing index row: {name}"
                );
            }
        }
    }
    let headings: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## Install",
            "## Quick start",
            "## Functions",
            "## Numbers with an uncertainty",
            "## Errors",
            "## Number types",
            "## Accuracy",
            "## Sources",
            "## Release notes",
            "## Help",
        ]
    );
}

// Given metadata, when checked, then search fields meet the requested size limits.
#[test]
fn package_search_metadata_limits() {
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (document, limit) in [(cargo, 200), (metadata, 350)] {
        let description = document
            .lines()
            .find(|line| line.starts_with("description = "));
        assert!(description.is_some_and(|line| {
            let value = line.trim_start_matches("description = ").trim_matches('"');
            !value.is_empty() && value.chars().count() <= limit
        }));
    }
    for (document, key, minimum, maximum) in [
        (cargo, "keywords", 1, 5),
        (metadata, "topics", 1, 20),
        (metadata, "search_phrases", 10, 20),
    ] {
        let values: Vec<_> = document
            .split_once(&format!("{key} = ["))
            .and_then(|(_, rest)| rest.split_once(']'))
            .map(|(list, _)| {
                list.split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        assert!(
            (minimum..=maximum).contains(&values.len()),
            "invalid {key} count"
        );
    }
}

// Given the reserved guide paths, when read, then each task has a runnable example and input/error/accuracy guidance.
#[test]
fn guides_cover_readme_tasks() {
    for name in [
        "solve-plane-frames-and-trusses",
        "element-stiffness-and-end-releases",
        "fixed-end-forces-from-member-loads",
        "beam-section-forces-and-deflection",
    ] {
        let path = format!("{}/docs/guide/{name}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).unwrap_or_default();
        for required in [
            "# ",
            "```rust\n",
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(guide.contains(required), "{name}: missing {required}");
        }
        assert!(guide.lines().count() <= 70, "{name}: too long");
        // Given a reported maximum, when the table is read, then both float columns match the report.
        let report = include_str!("../docs/validation-report.json");
        let accuracy = guide.split("## Accuracy").nth(1).unwrap_or_default();
        for row in accuracy.lines().filter(|line| line.starts_with("| `")) {
            let cells: Vec<_> = row.split('|').map(str::trim).collect();
            let function = cells[1].trim_matches('`');
            if cells.len() == 5 {
                for (kind, value) in [("f64", cells[2]), ("f32", cells[3])] {
                    let entry = report
                        .lines()
                        .find(|line| {
                            line.contains(&format!("\"function\": \"{function}\""))
                                && line.contains(&format!("\"type\": \"{kind}\""))
                        })
                        .unwrap();
                    assert!(entry.contains(&format!("\"worst\": {value}")));
                }
            }
        }
        let examples = include_str!("doc_examples.rs");
        for block in guide.split("```rust\n").skip(1) {
            let body = block.split("```").next().unwrap_or_default();
            let compact = |text: &str| {
                text.chars()
                    .filter(|c| !c.is_whitespace())
                    .collect::<String>()
                    .replace(",}", "}")
                    .replace(",]", "]")
                    .replace(",)", ")")
            };
            assert!(
                compact(examples).contains(&compact(body)),
                "{name}: example differs from test"
            );
        }
    }
}

fn link_targets(markdown: &str) -> Vec<&str> {
    // Text between fences is code, where `](` is not a link.
    markdown
        .split("```")
        .step_by(2)
        .flat_map(|prose| prose.split("](").skip(1))
        .filter_map(|rest| rest.split_once(')').map(|(target, _)| target))
        .collect()
}

fn guide_pages() -> Vec<std::path::PathBuf> {
    let guide = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    std::fs::read_dir(guide)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect()
}

// Given README.md and every guide page, when each link is followed, then it names a repository file.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = guide_pages();
    pages.push(root.join("README.md"));
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for target in link_targets(&text) {
            if target.starts_with("https://") {
                continue;
            }
            let (file, anchor) = target.split_once('#').unwrap_or((target, ""));
            let path = if file.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(file)
            };
            assert!(path.exists(), "{}: broken link {target}", page.display());
            assert!(
                path.canonicalize()
                    .unwrap()
                    .starts_with(root.canonicalize().unwrap()),
                "{}: link leaves the repository: {target}",
                page.display()
            );
            if !anchor.is_empty() {
                let linked = std::fs::read_to_string(path).unwrap();
                assert!(
                    linked
                        .lines()
                        .filter(|line| line.starts_with('#'))
                        .any(|line| {
                            let heading = line.trim_start_matches('#').trim().replace('`', "");
                            heading.to_lowercase().replace(' ', "-") == anchor
                        }),
                    "{}: broken anchor {target}",
                    page.display()
                );
            }
        }
    }
}

// Given the README function index and the guide folder, when the index is read, then it maps every page.
#[test]
fn guide_index_maps_every_task_page_and_function() {
    let readme = include_str!("../README.md");
    let index = include_str!("../docs/guide/index.md");
    let (pages, map) = index.split_once("## Which function do I need?").unwrap();
    for path in guide_pages() {
        let name = path.file_name().unwrap().to_str().unwrap();
        if name != "index.md" {
            let link = format!("]({name})");
            assert_eq!(pages.matches(&link).count(), 1, "one index line: {name}");
            assert!(map.contains(&link), "question map lacks {name}");
        }
    }
    for row in readme.lines().filter(|line| line.starts_with("| [`")) {
        let function = row.split('`').nth(1).unwrap();
        if function != "work_len" {
            assert!(
                map.contains(&format!("`{function}`")),
                "map lacks {function}"
            );
        }
    }
    assert!(
        !index.contains("```rust"),
        "add a test for each index block"
    );
}

// Given valid task inputs, when the guide example runs, then its mechanical property holds.
#[test]
fn solve_plane_frames_and_trusses_block_1() {
    use ricemath_frame::{
        Frame, Member, NodalLoad, Release, Support, frame_solve, member_end_forces, work_len,
    };
    let nodes = [[0.0_f64, 0.0], [2.0, 0.0]]; // m
    let members = [Member {
        start: 0,
        end: 1,
        e: 100.0,
        area: 2.0,
        inertia: 4.0,
        release: Release::Neither,
    }]; // kN/m², m², m⁴
    let supports = [Support {
        node: 0,
        fix: [true; 3],
        spring: [0.0; 3],
    }];
    let loads = [NodalLoad {
        node: 1,
        force: [0.0, -10.0, 0.0],
    }]; // kN, kN, kN·m
    let frame = Frame {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &[],
    };
    let mut work = [0.0; work_len(6)];
    let (mut disp, mut react, mut ends) = ([0.0; 6], [0.0; 6], [[0.0; 6]; 1]);
    frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
    member_end_forces(&frame, &disp, &mut ends).unwrap();
    println!("displacements [m, m, rad] per node: {disp:?}; reactions [kN, kN, kN·m]: {react:?}");
    println!("local member end forces [kN, kN, kN·m, kN, kN, kN·m]: {ends:?}");
    assert!((disp[4] + 1.0 / 15.0).abs() < 1e-12);
}

// Given valid task inputs, when the guide example runs, then its mechanical property holds.
#[test]
fn element_stiffness_and_end_releases_block_1() {
    use ricemath_frame::{
        Release, fef_uniform, frame_local_stiffness, released_fixed_end, released_local_stiffness,
    };
    let (e, area, inertia, l) = (100.0_f64, 2.0, 4.0, 2.0); // kN/m², m², m⁴, m
    let rigid = frame_local_stiffness(e, area, inertia, l).unwrap();
    let hinged = released_local_stiffness(e, area, inertia, l, Release::End).unwrap();
    let load = fef_uniform(-10.0, l).unwrap(); // kN/m
    let ends = released_fixed_end(l, load, Release::End).unwrap();
    println!("rigid stiffness: {rigid:?}; hinged stiffness: {hinged:?}");
    println!("released end forces [kN, kN, kN·m, kN, kN, kN·m]: {ends:?}");
    assert!(hinged[5].iter().all(|value| *value == 0.0));
    assert_eq!(ends[5], 0.0);
}

// Given valid task inputs, when the guide example runs, then its mechanical property holds.
#[test]
fn fixed_end_forces_from_member_loads_block_1() {
    use ricemath_frame::{MemberLoad, fef_axial_uniform, fef_uniform, local_load};
    let start = [0.0_f64, 0.0]; // m
    let end = [2.0, 0.0]; // m
    let [n, w] = local_load(0.0, -10.0, start, end).unwrap(); // kN/m of member length
    let transverse = fef_uniform(w, 2.0).unwrap();
    let axial = fef_axial_uniform(n, 2.0).unwrap();
    let fef = core::array::from_fn(|j| transverse[j] + axial[j]);
    let load = MemberLoad { member: 0, fef }; // pass in Frame.member_loads
    println!(
        "fixed-end forces [kN, kN, kN·m, kN, kN, kN·m]: {:?}",
        load.fef
    );
    assert!((load.fef[1] + load.fef[4] + w * 2.0).abs() < 1e-12);
}

// Given valid task inputs, when the guide example runs, then its mechanical property holds.
#[test]
fn beam_section_forces_and_deflection_block_1() {
    use ricemath_frame::{fef_uniform, section_deflection, section_forces};
    let (e, inertia, l, w) = (100.0_f64, 4.0, 2.0, -10.0); // kN/m², m⁴, m, kN/m
    let q = fef_uniform(w, l).unwrap(); // fixed-fixed beam, local end forces
    let d = [0.0; 6]; // local [u1, v1, theta1, u2, v2, theta2], m and rad
    let x = l / 2.0; // m from start
    let forces = section_forces(q, w, 0.0, l, x).unwrap();
    let displacement = section_deflection(d, e, inertia, w, l, x).unwrap();
    println!("[N, V, M] [kN, kN, kN·m]: {forces:?}; [u, v] [m]: {displacement:?}");
    assert_eq!(
        section_deflection(d, e, inertia, w, l, 0.0).unwrap(),
        [0.0; 2]
    );
    assert_eq!(
        section_deflection(d, e, inertia, w, l, l).unwrap(),
        [0.0; 2]
    );
}
