//! Says whether this processor has an x86-64 level. Exit 0: yes. Exit 3: no. Exit 2: bad use.
//! Build: `rustc tests/c-archives/cpu.rs`. Run: `cpu x86-64-v3` or `cpu x86-64-v4`.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has(level: &str) -> Option<bool> {
    use std::arch::is_x86_feature_detected as d;
    let v3 = d!("avx")
        && d!("avx2")
        && d!("bmi1")
        && d!("bmi2")
        && d!("f16c")
        && d!("fma")
        && d!("lzcnt")
        && d!("movbe");
    match level {
        "x86-64-v3" => Some(v3),
        "x86-64-v4" => Some(
            v3 && d!("avx512f")
                && d!("avx512bw")
                && d!("avx512cd")
                && d!("avx512dq")
                && d!("avx512vl"),
        ),
        _ => None,
    }
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has(_level: &str) -> Option<bool> {
    Some(false)
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    match has(&level) {
        Some(true) => println!("{level}: yes"),
        Some(false) => {
            println!("{level}: no");
            std::process::exit(3);
        }
        None => {
            eprintln!("usage: cpu x86-64-v3|x86-64-v4");
            std::process::exit(2);
        }
    }
}
