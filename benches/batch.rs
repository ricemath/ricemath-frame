//! Batch timings and checks of the measured document. No benchmark dependency is needed.

#[cfg(test)]
mod tests {
    use core::hint::black_box;
    use ricemath_frame::{
        BatchError, Float, Lane, batch_kernel, fef_couple, fef_couple_batch, fef_point,
        fef_point_batch, fef_uniform, fef_uniform_batch,
    };
    use std::time::Instant;

    type Scalar<T> = fn(T, T, T) -> Lane<T>;
    type Batch<T> = fn(&[T], &[T], &[T], &mut [Lane<T>]) -> Result<(), BatchError>;

    fn uniform<T: Float>(w: T, _: T, l: T) -> Lane<T> {
        fef_uniform(w, l)
    }

    fn uniform_batch<T: Float>(
        w: &[T],
        _: &[T],
        l: &[T],
        out: &mut [Lane<T>],
    ) -> Result<(), BatchError> {
        fef_uniform_batch(w, l, out)
    }

    fn timing(mut call: impl FnMut(), size: u32) -> f64 {
        let repeats = (1_000_000 / size).max(1);
        call();
        let mut samples = [0.0_f64; 5];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..repeats {
                call();
            }
            *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(repeats) / f64::from(size);
        }
        samples.sort_by(f64::total_cmp);
        samples[2]
    }

    fn measurements<T: Float>(size: u32) -> Vec<(f64, f64)> {
        let load: Vec<_> = (0..size)
            .map(|i| T::from_f64(-1.0 - f64::from(i % 31) / 8.0))
            .collect();
        let length: Vec<_> = (0..size)
            .map(|i| T::from_f64(2.0 + f64::from(i % 17) / 4.0))
            .collect();
        let position: Vec<_> = length.iter().map(|l| *l * T::from_f64(0.375)).collect();
        let mut out = vec![Ok([T::ZERO; 6]); load.len()];
        let functions: [(Scalar<T>, Batch<T>); 3] = [
            (uniform, uniform_batch),
            (fef_point, fef_point_batch),
            (fef_couple, fef_couple_batch),
        ];
        functions
            .into_iter()
            .map(|(scalar, batch)| {
                let scalar_time = timing(
                    || {
                        for (((o, p), a), l) in out
                            .iter_mut()
                            .zip(black_box(&load))
                            .zip(black_box(&position))
                            .zip(black_box(&length))
                        {
                            *o = scalar(*p, *a, *l);
                        }
                        black_box(&out);
                    },
                    size,
                );
                let batch_time = timing(
                    || {
                        batch(
                            black_box(&load),
                            black_box(&position),
                            black_box(&length),
                            &mut out,
                        )
                        .unwrap();
                        black_box(&out);
                    },
                    size,
                );
                (scalar_time, batch_time)
            })
            .collect()
    }

    // Given valid slices, when run explicitly in release mode, then print median ns per element.
    #[test]
    #[ignore = "explicit timing run; the gate runs only the document checks"]
    fn measure() {
        assert!(!black_box(cfg!(debug_assertions)), "use cargo bench");
        println!("Kernel: {}", batch_kernel());
        if cfg!(feature = "simd") && option_env!("RICEMATH_FORCE_SCALAR").is_none() {
            assert_ne!(
                batch_kernel(),
                "scalar",
                "SIMD measurements need a supported processor"
            );
        }
        for size in [64, 1_000, 100_000] {
            for (float, rows) in [
                ("f32", measurements::<f32>(size)),
                ("f64", measurements::<f64>(size)),
            ] {
                for (name, (scalar, batch)) in FUNCTIONS.into_iter().zip(rows) {
                    println!("| `{name}` | {float} | {size} | {scalar:.3} | {batch:.3} |");
                }
            }
        }
    }

    const FUNCTIONS: [&str; 3] = ["fef_uniform_batch", "fef_point_batch", "fef_couple_batch"];
    const SIZES: [usize; 3] = [64, 1_000, 100_000];

    // Given the measured document, when read, then every function and size has three timings.
    #[test]
    fn measured_table_and_commands() {
        let document = std::fs::read_to_string("docs/benchmarks.md").unwrap();
        assert!(document.contains("| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |"));
        let rows: Vec<_> = document
            .lines()
            .filter(|line| line.starts_with("| `fef_") && line.contains("_batch` |"))
            .collect();
        assert_eq!(rows.len(), 18);
        for name in FUNCTIONS {
            for float in ["f32", "f64"] {
                for size in SIZES {
                    let prefix = format!("| `{name}` | {float} | {size} | ");
                    let selected: Vec<_> =
                        rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                    assert_eq!(selected.len(), 1, "missing or duplicate: {prefix}");
                    let fields: Vec<_> = selected[0]
                        .trim_matches('|')
                        .split('|')
                        .map(str::trim)
                        .collect();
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
