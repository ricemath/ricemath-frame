//! Given/When/Then: the Perl 3-D functions agree with Rust bit for bit.

mod outside_program;
use ricemath_frame::frame3d;
use std::path::Path;
use std::process::Command;

const SCRIPT: &str = r"
use strict; use warnings;
use Math::RiceMath::Frame;
my @m = ( 200, 80, 5, 2, 3, 1 );
my @g = ( [ 1, 1, 1 ], [ 3, 4, 7 ], [ 0, 0, 1 ] );
for my $v (
    Math::RiceMath::Frame::frame3d_rotation(@g),
    Math::RiceMath::Frame::frame3d_local_stiffness( @m, 4 ),
    Math::RiceMath::Frame::frame3d_global_stiffness( @m, @g ),
    Math::RiceMath::Frame::frame3d_amplify_p_delta_af( 2, 30, 100 ),
    Math::RiceMath::Frame::frame3d_combine( [ [ 1, 2 ], [ 3, 5 ] ], [ 0.3, -0.7 ] ),
) {
    print join( q{ }, map { unpack 'H16', pack 'd>', $_ } @{$v} ), $/;
}
";

fn hex(values: &[f64]) -> String {
    let words: Vec<String> = values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect();
    words.join(" ")
}

// Given the built C library, when Perl calls each 3-D function, then every bit equals Rust.
#[test]
fn perl_matches_rust() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !outside_program::program_starts("perl") {
        return;
    }
    let has_ffi = Command::new("perl")
        .args(["-MFFI::Platypus", "-e1"])
        .env("PERL5LIB", perl5lib())
        .status()
        .is_ok_and(|s| s.success());
    if !has_ffi {
        println!("SKIPPED: Perl FFI::Platypus");
        return;
    }
    let target = root.join("target/perl-frame3d");
    let built = Command::new(env!("CARGO"))
        .current_dir(root)
        .args(["build", "--offline", "--locked", "--release"])
        .args(["-p", "ricemath-frame-capi", "--target-dir"])
        .arg(&target)
        .status()
        .unwrap();
    assert!(built.success());
    let library = target.join("release").join(format!(
        "{}ricemath_frame_capi{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    ));
    let output = Command::new("perl")
        .arg("-I")
        .arg(root.join("perl/lib"))
        .args(["-e", SCRIPT])
        .env("PERL5LIB", perl5lib())
        .env("RICEMATH_FRAME_LIB", library)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");

    let (start, end, up) = ([1.0, 1.0, 1.0], [3.0, 4.0, 7.0], [0.0, 0.0, 1.0]);
    let rotation = frame3d::rotation(start, end, up).unwrap();
    let local = frame3d::local_stiffness(200.0, 80.0, 5.0, 2.0, 3.0, 1.0, 4.0).unwrap();
    let global = frame3d::global_stiffness(
        frame3d::Section3 {
            e: 200.0,
            g: 80.0,
            area: 5.0,
            iy: 2.0,
            iz: 3.0,
            j: 1.0,
        },
        start,
        end,
        up,
    )
    .unwrap();
    let amplified = frame3d::amplify_p_delta_af(2.0, 30.0, 100.0).unwrap();
    let mut combined = [0.0; 2];
    let cases: [&[f64]; 2] = [&[1.0, 2.0], &[3.0, 5.0]];
    frame3d::combine(&cases, &[0.3, -0.7], &mut combined).unwrap();
    let expected = [
        hex(rotation.as_flattened()),
        hex(local.as_flattened()),
        hex(global.as_flattened()),
        hex(&[amplified]),
        hex(&combined),
    ];
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().collect::<Vec<_>>(), expected);
}

fn perl5lib() -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    let rest = std::env::var("PERL5LIB").unwrap_or_default();
    format!("{home}/perl5/lib/perl5:{rest}")
}
