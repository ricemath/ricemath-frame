// Makes libm_vectors.tsv: columns kind, x bits, y bits, result bits (hex). The result comes
// from the libm crate of Cargo.lock. Build it in a scratch crate with the libm dependency.
fn main() {
    println!("# generator: ada/tests/gen_libm_vectors.rs; libm 0.2.16");
    println!("kind\tx\ty\tresult");
    let mut s: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = || {
        s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        s
    };
    let specials64: [u64; 10] = [
        0, 1, 0x000f_ffff_ffff_ffff, 0x0010_0000_0000_0000, 0x7fef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000, 0x7ff8_0000_0000_0000, 0x8000_0000_0000_0000,
        0x3ff0_0000_0000_0000, 0xfff0_0000_0000_0000,
    ];
    let specials32: [u32; 10] = [
        0, 1, 0x007f_ffff, 0x0080_0000, 0x7f7f_ffff, 0x7f80_0000, 0x7fc0_0000, 0x8000_0000,
        0x3f80_0000, 0xff80_0000,
    ];
    for &a in &specials64 {
        for &b in &specials64 {
            let (x, y) = (f64::from_bits(a), f64::from_bits(b));
            println!("hypot64\t{a:016x}\t{b:016x}\t{:016x}", libm::hypot(x, y).to_bits());
        }
    }
    for &a in &specials32 {
        for &b in &specials32 {
            let (x, y) = (f32::from_bits(a), f32::from_bits(b));
            println!("hypot32\t{a:08x}\t{b:08x}\t{:08x}", libm::hypotf(x, y).to_bits());
        }
    }
    for _ in 0..400 {
        let (a, b) = (next(), next());
        // Spread the exponents so the scaling branches run.
        let a = (a & 0x800f_ffff_ffff_ffff) | ((next() % 2047) << 52);
        let b = (b & 0x800f_ffff_ffff_ffff) | ((next() % 2047) << 52);
        let (x, y) = (f64::from_bits(a), f64::from_bits(b));
        println!("hypot64\t{a:016x}\t{b:016x}\t{:016x}", libm::hypot(x, y).to_bits());
        println!("sqrt64\t{a:016x}\t{b:016x}\t{:016x}", libm::sqrt(x).to_bits());
        let (c, d) = ((next() >> 32) as u32, (next() >> 32) as u32);
        let c = (c & 0x807f_ffff) | (((next() % 255) as u32) << 23);
        let d = (d & 0x807f_ffff) | (((next() % 255) as u32) << 23);
        let (u, v) = (f32::from_bits(c), f32::from_bits(d));
        println!("hypot32\t{c:08x}\t{d:08x}\t{:08x}", libm::hypotf(u, v).to_bits());
        println!("sqrt32\t{c:08x}\t{d:08x}\t{:08x}", libm::sqrtf(u).to_bits());
    }
}
