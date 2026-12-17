//! Prints the Rust results of the inclined and band functions as bit patterns.
//! Build against the release library, run, and save the output as
//! `ada/tests/inclined_band_vectors.tsv` and `perl/t/inclined_band.tsv`:
//! `cargo build --release && rustc --edition 2024 ada/tests/gen_inclined_band_vectors.rs
//! --extern ricemath_frame=target/release/libricemath_frame.rlib -L target/release/deps`
use ricemath_frame::{band, inclined};

macro_rules! vectors {
    ($t:ty, $tag:literal) => {{
        let line = |name: &str, v: &[$t]| {
            let hex: Vec<String> = v
                .iter()
                .map(|x| format!("{:016x}", u64::from(x.to_bits())))
                .collect();
            println!("{}\t{name}\t{}", $tag, hex.join(","));
        };
        let (c, s): ($t, $t) = (0.6, 0.8);
        let t = inclined::inclined_rotation(c, s).unwrap();
        line("rotation", t.as_flattened());
        // Order 6, half-bandwidth 2, with values that are not exact in binary.
        let a: Vec<$t> = (0..36_u8)
            .map(|k| match (k / 6).abs_diff(k % 6) {
                0 => 7.3 + <$t>::from(k / 6) / 3.0,
                1 => -1.7,
                2 => 0.3,
                _ => 0.0,
            })
            .collect();
        let f: Vec<$t> = (0..6_u8).map(|i| <$t>::from(i) / 7.0 + 1.1).collect();
        let (mut k, mut g) = (a.clone(), f.clone());
        inclined::inclined_restrain(&mut k, &mut g, 1, c, s).unwrap();
        line("restrain_k", &k);
        line("restrain_f", &g);
        let mut v = f.clone();
        inclined::inclined_restore(&mut v, 1, c, s).unwrap();
        line("restore", &v);
        let bw = band::half_bandwidth(&a, 6).unwrap();
        assert_eq!(bw, 2);
        let mut m = vec![9.0; 18];
        band::band_from_dense(&a, 6, bw, &mut m).unwrap();
        line("band", &m);
        let mut b = f.clone();
        band::band_ldlt_solve(&mut m, bw, &mut b).unwrap();
        line("factors", &m);
        line("solution", &b);
        line("matrix", &a);
        line("load", &f);
    }};
}

fn main() {
    vectors!(f64, "f64");
    vectors!(f32, "f32");
}
