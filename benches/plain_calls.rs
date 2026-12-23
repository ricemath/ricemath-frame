//! Time per call of the three most used plain scalar functions. No benchmark dependency is needed.
//! Run: `cargo test --offline --release --bench plain_calls -- --nocapture --test-threads=1`

#[cfg(test)]
mod tests {
    use core::hint::black_box;
    use ricemath_frame::{fef_point, fef_uniform, frame_local_stiffness};
    use std::time::Instant;

    const CALLS: u32 = 200_000;
    const ROUNDS: usize = 7;

    /// Median over the rounds of nanoseconds per call.
    fn timing(mut call: impl FnMut()) -> f64 {
        call();
        let mut times: Vec<f64> = (0..ROUNDS)
            .map(|_| {
                let start = Instant::now();
                for _ in 0..CALLS {
                    call();
                }
                start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS)
            })
            .collect();
        times.sort_by(f64::total_cmp);
        times[ROUNDS / 2]
    }

    #[test]
    fn plain_call_times() {
        let uniform64 = timing(|| {
            let _ = black_box(fef_uniform(black_box(10.0_f64), black_box(5.0)));
        });
        let uniform32 = timing(|| {
            let _ = black_box(fef_uniform(black_box(10.0_f32), black_box(5.0)));
        });
        let point64 = timing(|| {
            let _ = black_box(fef_point(
                black_box(10.0_f64),
                black_box(1.5),
                black_box(5.0),
            ));
        });
        let point32 = timing(|| {
            let _ = black_box(fef_point(
                black_box(10.0_f32),
                black_box(1.5),
                black_box(5.0),
            ));
        });
        let stiff64 = timing(|| {
            let _ = black_box(frame_local_stiffness(
                black_box(200.0_f64),
                black_box(0.5),
                black_box(0.125),
                black_box(5.0),
            ));
        });
        let stiff32 = timing(|| {
            let _ = black_box(frame_local_stiffness(
                black_box(200.0_f32),
                black_box(0.5),
                black_box(0.125),
                black_box(5.0),
            ));
        });
        println!("fef_uniform f64 {uniform64:.3}");
        println!("fef_uniform f32 {uniform32:.3}");
        println!("fef_point f64 {point64:.3}");
        println!("fef_point f32 {point32:.3}");
        println!("frame_local_stiffness f64 {stiff64:.3}");
        println!("frame_local_stiffness f32 {stiff32:.3}");
        for t in [uniform64, uniform32, point64, point32, stiff64, stiff32] {
            assert!(t.is_finite() && t > 0.0);
        }
    }
}
