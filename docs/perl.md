# Perl binding

## Status

`Math::RiceMath::Frame` (directory `perl/`) is a Perl distribution of this repository. It is not on CPAN and nothing is uploaded.

## Why this route

The module calls the C library of `capi/` (see [c-api.md](c-api.md)) with FFI::Platypus. No Perl code repeats the mechanics, so every number has the bits of the Rust core. The module computes linear elastic displacements, reactions and member forces only.

## Setup

1. Build the C library: `cargo build --release -p ricemath-frame-capi`.
2. Install FFI::Platypus (version 2.00 or later); the tests also need Test2::V0.
3. Set `RICEMATH_FRAME_LIB` to the path of `libricemath_frame_capi.so` (`.dylib` on macOS). Without it the module looks in `target/release/` of the repository, and throws `Math::RiceMath::Frame::Error::LibraryNotFound` when the file is missing.
4. Run `perl -Iperl/lib perl/examples/example.pl`.

The library loads on the first call, so the module can be loaded without FFI::Platypus.

## API

Import functions by name: `use Math::RiceMath::Frame qw(fef_uniform);`. Each function also has an `_f32` twin that uses f32. Vectors are array references; matrices are flat row-major array references.

| Function | Arguments | Result |
| --- | --- | --- |
| `frame_local_stiffness` (and `frame_local_stiffness_f32`) | `e`, `a`, `i`, `l` | 36 entries |
| `frame_global_stiffness` (and `frame_global_stiffness_f32`) | `e`, `a`, `i`, `start`, `end` | 36 entries |
| `truss_global_stiffness` (and `truss_global_stiffness_f32`) | `e`, `a`, `start`, `end` | 16 entries |
| `frame_local_geometric_stiffness` (and `frame_local_geometric_stiffness_f32`) | `n`, `l` | 36 entries |
| `frame_global_geometric_stiffness` (and `frame_global_geometric_stiffness_f32`) | `n`, `start`, `end` | 36 entries |
| `fef_uniform` (and `fef_uniform_f32`) | `w`, `l` | 6 entries |
| `fef_partial_uniform` (and `fef_partial_uniform_f32`) | `w`, `a`, `b`, `l` | 6 entries |
| `fef_point` (and `fef_point_f32`) | `p`, `a`, `l` | 6 entries |
| `fef_couple` (and `fef_couple_f32`) | `m`, `a`, `l` | 6 entries |
| `ldlt_solve` (and `ldlt_solve_f32`) | `a`, `b` | hash reference with a and b |
| `work_len` (and `work_len_f32`) | `n` | work count |
| `check_slices` (and `check_slices_f32`) | `n`, `work`, `disp`, `react` | n on success |
| `local_load` (and `local_load_f32`) | `qx`, `qy`, `start`, `end` | 2 entries |
| `projected_load` (and `projected_load_f32`) | `qy`, `start`, `end` | 2 entries |
| `released_local_stiffness` (and `released_local_stiffness_f32`) | `e`, `a`, `i`, `l`, `release` | 36 entries |
| `timoshenko_local_stiffness` (and `timoshenko_local_stiffness_f32`) | `e`, `g`, `a`, `a_shear`, `i`, `l` | 36 entries |
| `timoshenko_global_stiffness` (and `timoshenko_global_stiffness_f32`) | `e`, `g`, `a`, `a_shear`, `i`, `start`, `end` | 36 entries |
| `released_fixed_end` (and `released_fixed_end_f32`) | `l`, `fef`, `release` | 6 entries |
| `spring_local_stiffness` (and `spring_local_stiffness_f32`) | `e`, `a`, `i`, `l`, `k1`, `k2` | 36 entries |
| `spring_fixed_end` (and `spring_fixed_end_f32`) | `e`, `i`, `l`, `k1`, `k2`, `fef` | 6 entries |
| `frame_solve` (and `frame_solve_f32`) | `frame`, `work`, `disp`, `react` | undef (updates caller arrays) |
| `member_end_forces` (and `member_end_forces_f32`) | `frame`, `disp`, `out` | undef (updates caller arrays) |
| `frame_solve_with_axial` (and `frame_solve_with_axial_f32`) | `frame`, `axial`, `work`, `disp`, `react` | undef (updates caller arrays) |
| `frame_solve_p_delta` (and `frame_solve_p_delta_f32`) | `frame`, `max_iter`, `tol`, `axial`, `work`, `disp`, `react` | undef; solvers update arrays; frame_solve_p_delta returns the iteration count |
| `frame_solve_prescribed` (and `frame_solve_prescribed_f32`) | `frame`, `prescribed`, `work`, `disp`, `react` | undef (updates caller arrays) |
| `fef_thermal` (and `fef_thermal_f32`) | `e`, `a`, `i`, `alpha`, `dt`, `dt_grad`, `depth` | 6 entries |
| `truss_solve` (and `truss_solve_f32`) | `truss`, `work`, `disp`, `react` | undef (updates caller arrays) |
| `bar_forces` (and `bar_forces_f32`) | `truss`, `disp`, `out` | undef (updates caller arrays) |
| `truss_solve_imposed` (and `truss_solve_imposed_f32`) | `truss`, `strain`, `prescribed`, `work`, `disp`, `react` | undef (updates caller arrays) |
| `bar_forces_imposed` (and `bar_forces_imposed_f32`) | `truss`, `strain`, `disp`, `out` | undef (updates caller arrays) |
| `fef_linear` (and `fef_linear_f32`) | `w1`, `w2`, `a`, `b`, `l` | 6 entries |
| `fef_axial_uniform` (and `fef_axial_uniform_f32`) | `n`, `l` | 6 entries |
| `fef_axial_point` (and `fef_axial_point_f32`) | `p`, `a`, `l` | 6 entries |
| `section_forces` (and `section_forces_f32`) | `q`, `w`, `n`, `l`, `x` | [N, V, M] |
| `section_deflection` (and `section_deflection_f32`) | `d`, `e`, `i`, `w`, `l`, `x` | [u, v] |
| `section_forces_point` (and `section_forces_point_f32`) | `q`, `p`, `a`, `l`, `x` | [N, V, M] |
| `section_forces_linear` (and `section_forces_linear_f32`) | `q`, `w1`, `w2`, `a`, `b`, `l`, `x` | [N, V, M] |
| `section_forces_couple` (and `section_forces_couple_f32`) | `q`, `m`, `a`, `l`, `x` | [N, V, M] |
| `section_deflection_point` (and `section_deflection_point_f32`) | `d`, `e`, `i`, `p`, `a`, `l`, `x` | [u, v] |
| `section_deflection_couple` (and `section_deflection_couple_f32`) | `d`, `e`, `i`, `m`, `a`, `l`, `x` | [u, v] |
| `section_deflection_linear` (and `section_deflection_linear_f32`) | `d`, `e`, `i`, `load`, `l`, `x` | [u, v] |

Models are hash references with `nodes`, `bars` or `members`, `supports`, `loads` and (frame only) `member_loads`; each value is an array of record arrays in the field order of the C API. Indices start at zero. Slice lengths follow the C API, and distinct arguments must use distinct arrays.

## Errors

A nonzero C status throws an object of a subclass of `Math::RiceMath::Frame::Error`: `InvalidInput`, `Unstable`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`. Catch it with `eval` and test it with `->isa`. Accessors: `status`, `kind`, `kind_name`, `field`, `reason`, `position` (zero based or undef), `expected`, `found`, `index`, `expected_value`, `found_value`. The object stringifies to a message.

## Lint and tests

The gate (`tools/gate.sh`) runs these Perl steps: `perl -c` and `podchecker`, perlcritic at severity 3 with `perl/.perlcriticrc`, perltidy with `perl/.perltidyrc` (no change allowed), and `prove -I perl/lib -r perl/t` with the C library and the fixture results of the Rust core. A policy exception is written as `## no critic (Policy::Name) -- reason`, and the reason is required.

The test `perl/t/20-docs.t` runs the example and compares its output with this document. The test `perl/t/21-dist.t` builds the distribution in a temporary copy.

## Example

The script `perl/examples/example.pl`:

```perl
package main;

use 5.020;
use strict;
use warnings;
use Math::RiceMath::Frame qw(
    frame_local_stiffness fef_uniform truss_global_stiffness section_forces
    ldlt_solve work_len
);

sub row {
    my ( $label, @values ) = @_;
    return sprintf "%-8s %s\n", $label, join q{ },
        map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @values;
}

# Stiffness of a beam element: the first row of the 6 by 6 matrix.
my $k = frame_local_stiffness( 200.0, 0.01, 0.0001, 4.0 );
print row( 'stiff', @{$k}[ 0 .. 5 ] );

# Fixed-end forces of a uniform load.
my $fef = fef_uniform( 10.0, 4.0 );
print row( q{fef}, @{$fef} );

# Global stiffness of a truss bar: the diagonal of the 4 by 4 matrix.
my $bar = truss_global_stiffness( 200.0, 0.01, [ 0.0, 0.0 ], [ 3.0, 4.0 ] );
print row( 'bar', map { $bar->[ 5 * $_ ] } 0 .. 3 );

# Section forces at mid span of a uniformly loaded beam.
print row( 'section', @{ section_forces( $fef, 10.0, 0.0, 4.0, 2.0 ) } );

# Solution of a small symmetric system.
my $solved = ldlt_solve( [ 4.0, 1.0, 1.0, 3.0 ], [ 1.0, 2.0 ] );
print row( 'solve', @{ $solved->{b} } );
printf "work     %d\n", work_len(3);

# An invalid input throws an object that is checked with isa.
my $ok = eval { frame_local_stiffness( 200.0, 0.01, 0.0001, 0.0 ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::Frame::Error') ) {
    printf "error    %s\n", $@->kind_name;
}

1;
```

Its output:

<!-- expected output of perl/examples/example.pl -->
```text
stiff    0.5000 0.0000 0.0000 -0.5000 0.0000 0.0000
fef      0.0000 -20.0000 -13.3333 0.0000 -20.0000 13.3333
bar      0.1440 0.2560 0.1440 0.2560
section  0.0000 0.0000 -6.6667
solve    0.0909 0.6364
work     12
error    invalid_input
```
