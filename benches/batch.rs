//! Batch timings and checks of the measured document. No benchmark dependency is needed.

#[cfg(test)]
mod tests {
    const FUNCTIONS: [&str; 3] = ["fef_uniform_batch", "fef_point_batch", "fef_couple_batch"];
    const SIZES: [usize; 3] = [64, 1_000, 100_000];

    // Given the measured document, when read, then every function and size has three timings.
    #[test]
    fn measured_table_and_commands() {
        let document = std::fs::read_to_string("docs/benchmarks.md").unwrap();
        assert!(document.contains("| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |"));
        let rows: Vec<_> = document.lines().filter(|line| line.starts_with("| `fef_")).collect();
        assert_eq!(rows.len(), 36);
        for name in FUNCTIONS {
            for float in ["f32", "f64"] {
                for size in SIZES {
                    let prefix = format!("| `{name}` | {float} | {size} | ");
                    let selected: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                    assert_eq!(selected.len(), 1, "missing or duplicate: {prefix}");
                    let fields: Vec<_> = selected[0].trim_matches('|').split('|').map(str::trim).collect();
                    assert_eq!(fields.len(), 6);
                    for field in &fields[3..] {
                        let value: f64 = field.parse().unwrap();
                        assert!(value.is_finite() && value > 0.0);
                    }
                }
            }
        }
        for command in [
            "cargo bench --offline --locked -j 2 --bench batch -- --test --ignored --nocapture",
            "cargo bench --offline --locked -j 2 --features simd --bench batch -- --test --ignored --nocapture",
        ] {
            assert!(document.contains(command));
        }
        assert!(document.contains("Processor family:"));
        assert!(document.contains("Compiler:"));
    }

    // Given the README, when read, then it explains opt-in SIMD and identical result bits.
    #[test]
    fn readme_simd_instructions() {
        let readme = include_str!("../README.md");
        assert!(readme.contains("features = [\"simd\"]"));
        assert!(readme.contains("same bits"));
        assert!(readme.contains("off by default"));
        assert!(readme.contains("docs/benchmarks.md"));
    }
}
