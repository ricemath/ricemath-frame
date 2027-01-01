# Math::RiceMath::Frame, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

The Perl module `Math::RiceMath::Frame` is the Perl version of the Rust library `ricemath-frame`. It is a Perl distribution in the folder `perl/` of the repository. You can install it from CPAN.

This library tells you how a structure of beams or bars bends and what forces it carries.
You describe the structure: where the joints are, which bars join them, and which joints are held in place.
You also describe the loads, for example the weight on a floor beam.
The library then tells you how far each joint moves, what force each support must give, and what forces act inside each bar.
A person who designs a roof, a bridge or a machine frame uses it to see how the structure behaves.
Example: a steel beam sticks out of a wall like a diving board, and a person stands on its tip.
The library tells you how far the tip goes down and how hard the wall must hold the beam.
The library only calculates forces and movements. It does not say if a design is safe. A qualified person must check that.

## Install

Install the prebuilt C library from the [project releases](https://github.com/ricemath/ricemath-frame/releases). Set `RICEMATH_FRAME_LIB` to its path. You can also install the library in a system library path.

Install the Perl module from CPAN with `cpanm Math::RiceMath::Frame`. Read the [Math::RiceMath::Frame module page](https://metacpan.org/pod/Math::RiceMath::Frame).

- You need Perl 5.20 or later and FFI::Platypus version 2.00 or later. The tests also need Test2::V0.
- Native library discovery supports Linux `.so`, macOS `.dylib`, and Windows `.dll`.

1. Get the code: `git clone https://github.com/ricemath/ricemath-frame` and `cd ricemath-frame`.
2. Build the C library: `cargo build --release -p ricemath-frame-capi`.
3. Tell the module where the library is: `export RICEMATH_FRAME_LIB=$PWD/target/release/libricemath_frame_capi.so`. Without it, the module checks optional `Alien::RiceMath`, installed share directories, optional `FFI::CheckLib`, system paths, and `target/release/` of the repository, in that order. If it finds no file, it throws `Math::RiceMath::Frame::Error::LibraryNotFound`.
4. Run a program with `perl -Iperl/lib program.pl`.

The library loads on the first call. So you can load the module without FFI::Platypus.

Import line:

```text
use Math::RiceMath::Frame qw(fef_uniform);
```

## Quick start

This program gets a result. It is the script `perl/examples/example.pl`:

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

This program shows an error:

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(frame_local_stiffness);

my $ok = eval { frame_local_stiffness( 0.0, 0.01, 0.0001, 4.0 ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::Frame::Error') ) {
    print 'kind: ', $@->kind_name, "\n";
    print 'field: ', $@->field, "\n";
    print 'reason: ', $@->reason, "\n";
}
```

```text
kind: invalid_input
field: e
reason: must be finite and greater than 0
```

## Functions

Import a function by name. Each function also has an `_f32` twin that works in `f32`. A vector is an array reference. A matrix is one flat array reference, row by row.

A model is a hash reference with the keys `nodes`, `bars` (truss) or `members` (frame), `supports`, `loads` and (frame only) `member_loads`. Each value is an array of records, and each record is an array in this order:

- node: `[x, y]`
- bar: `[start, end, e, area]`
- member: `[start, end, e, area, inertia, release]`
- support: `[node, fix_x, fix_y, fix_r, kx, ky, kr]`
- load: `[node, fx, fy, m]`
- member load: `[member, N1, V1, M1, N2, V2, M2]`

Counting starts at 0. A group that you leave out is empty. A solver fills the arrays that you give it, so give distinct arrays for `disp`, `react` and `work`. The examples below are complete programs.

| Perl name | What it does |
|---|---|
| [`frame_local_stiffness`](#frame_local_stiffness) | Tells you how stiff one beam is, in the axes of the beam. |
| [`frame_global_stiffness`](#frame_global_stiffness) | Tells you how stiff one beam is, when it lies at any angle in the structure. |
| [`truss_global_stiffness`](#truss_global_stiffness) | Tells you how stiff one truss bar is, when it lies at any angle. |
| [`frame_local_geometric_stiffness`](#frame_local_geometric_stiffness) | Tells you how an axial force changes the stiffness of one beam, in the axes of the beam. |
| [`frame_global_geometric_stiffness`](#frame_global_geometric_stiffness) | Tells you how an axial force changes the stiffness of one beam that lies at any angle. |
| [`fef_uniform`](#fef_uniform) | Tells you the end forces of a beam that carries an even load along its whole length. |
| [`fef_partial_uniform`](#fef_partial_uniform) | Tells you the end forces of a beam when an even load covers only a part of it. |
| [`fef_point`](#fef_point) | Tells you the end forces of a beam that carries one force at one place. |
| [`fef_couple`](#fef_couple) | Tells you the end forces of a beam that carries one turning force at one place. |
| [`ldlt_solve`](#ldlt_solve) | Solves a small system of equations `A x = b` for the symmetric matrix `A`. |
| [`work_len`](#work_len) | Tells you how much work space the solvers need. |
| [`check_slices`](#check_slices) | Checks that the work, movement and reaction lists are long enough for `n` degrees of freedom. |
| [`local_load`](#local_load) | Turns a load that you know in global directions into the directions along and across a member. |
| [`projected_load`](#projected_load) | Turns a vertical load that is given for each horizontal length into a load for each member length. |
| [`released_local_stiffness`](#released_local_stiffness) | Tells you how stiff a beam is when one or both ends have a hinge. |
| [`timoshenko_local_stiffness`](#timoshenko_local_stiffness) | Tells you how stiff one beam is when the beam can also bend by shear. |
| [`timoshenko_global_stiffness`](#timoshenko_global_stiffness) | Tells you how stiff one shear-flexible beam is when it lies at any angle. |
| [`released_fixed_end`](#released_fixed_end) | Changes the end forces of a load when a member has a hinge. |
| [`spring_local_stiffness`](#spring_local_stiffness) | Tells you how stiff a beam is when each end sits in a rotation spring. |
| [`spring_fixed_end`](#spring_fixed_end) | Changes the end forces of a load when the member ends sit in rotation springs. |
| [`fef_thermal`](#fef_thermal) | Tells you the end forces that heat puts into a beam that cannot grow or bend. |
| [`fef_linear`](#fef_linear) | Tells you the end forces of a beam that carries a load that grows or falls in a straight line. |
| [`fef_axial_uniform`](#fef_axial_uniform) | Tells you the end forces of a beam that carries an even load along its own axis. |
| [`fef_axial_point`](#fef_axial_point) | Tells you the end forces of a beam that carries one push or pull along its axis at one place. |
| [`frame_solve`](#frame_solve) | Tells you how a whole frame moves under its loads, and what force and moment each support gives. |
| [`member_end_forces`](#member_end_forces) | Tells you the forces at both ends of each member after you solved a frame. |
| [`frame_solve_with_axial`](#frame_solve_with_axial) | Tells you how a frame moves when you give the axial force of each member. |
| [`frame_solve_p_delta`](#frame_solve_p_delta) | Tells you how a frame moves when its own axial forces change its stiffness. |
| [`frame_solve_prescribed`](#frame_solve_prescribed) | Tells you how a frame behaves when a support moves by a known amount, for example a support that settles. |
| [`inclined_rotation`](#inclined_rotation) | Gives the node rotation matrix as nine numbers in row order.  |
| [`inclined_restrain`](#inclined_restrain) | Rotates node $node (from 0) of the dense row-order system and fixes its local y movement. Returns a hash with new arrays k and f. |
| [`inclined_restore`](#inclined_restore) | Returns a new array with the values of node $node turned back to global axes. |
| [`half_bandwidth`](#half_bandwidth) | Gives the half-bandwidth of the symmetric n by n matrix in row order. |
| [`band_from_dense`](#band_from_dense) | Returns the lower band of the matrix, n * (bw + 1) numbers. |
| [`band_ldlt_solve`](#band_ldlt_solve) | Solves the banded system. Returns a hash with new arrays band (the factors) and b (the solution). |
| [`truss_solve`](#truss_solve) | Tells you how a whole truss moves under its loads, and what force each support gives. |
| [`bar_forces`](#bar_forces) | Tells you the pull or push in each bar of a truss after you solved it. |
| [`truss_solve_imposed`](#truss_solve_imposed) | Tells you how a truss moves when some bars have an imposed strain (for example from heat) or when a support moves by a known amount. |
| [`bar_forces_imposed`](#bar_forces_imposed) | Tells you the pull or push in each bar of a truss that you solved with an imposed strain. |
| [`section_forces`](#section_forces) | Tells you the axial force, shear force and moment at one place along a member. |
| [`section_deflection`](#section_deflection) | Tells you how far a member bends at one place along its length. |
| [`section_forces_point`](#section_forces_point) | Tells you the axial force, shear force and moment at one place along a member that carries one point force. |
| [`section_forces_linear`](#section_forces_linear) | Tells you the axial force, shear force and moment at one place along a member that carries a load that grows or falls in a straight line. |
| [`section_forces_couple`](#section_forces_couple) | Tells you the axial force, shear force and moment at one place along a member that carries one turning force (a couple). |
| [`section_deflection_point`](#section_deflection_point) | Tells you how far a member bends at one place when it carries one point force. |
| [`section_deflection_couple`](#section_deflection_couple) | Tells you how far a member bends at one place when it carries one turning force (a couple). |
| [`section_deflection_linear`](#section_deflection_linear) | Tells you how far a member bends at one place when it carries a load that grows or falls in a straight line. |

### `frame_local_stiffness`

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.

- **Call:** `Math::RiceMath::Frame::frame_local_stiffness( $e, $a, $i, $l )` (import it with `use Math::RiceMath::Frame qw(frame_local_stiffness);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$a` | number | length squared | cross-section area | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$l` | number | length | member length | finite, more than 0 |

- **Result:** array reference of 36 numbers, row by row. A 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`). The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `frame_local_stiffness_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(frame_local_stiffness);

my $r = frame_local_stiffness( 200000.0, 0.01, 0.0001, 4.0 );
print "row 0: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r}[ 0 .. 5 ] ), "\n";
```

```text
row 0: 500.0000 0.0000 0.0000 -500.0000 0.0000 0.0000
```

- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.

### `frame_global_stiffness`

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.

- **Call:** `Math::RiceMath::Frame::frame_global_stiffness( $e, $a, $i, $start, $end )` (import it with `use Math::RiceMath::Frame qw(frame_global_stiffness);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$a` | number | length squared | cross-section area | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$start` | array reference of 2 numbers | length | start point [x, y] | finite, not the same as end |
| `$end` | array reference of 2 numbers | length | end point [x, y] | finite, not the same as start |

- **Result:** array reference of 36 numbers, row by row. A 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `frame_global_stiffness_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(frame_global_stiffness);

my $r = frame_global_stiffness( 200000.0, 0.01, 0.0001, [ 0, 0 ], [ 3, 4 ] );
print "row 0: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r}[ 0 .. 5 ] ), "\n";
```

```text
row 0: 145.2288 191.0784 -3.8400 -145.2288 -191.0784 -3.8400
```

- **Method:** It builds the local table and turns it into global axes with the angle of the beam.

### `truss_global_stiffness`

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.

- **Call:** `Math::RiceMath::Frame::truss_global_stiffness( $e, $a, $start, $end )` (import it with `use Math::RiceMath::Frame qw(truss_global_stiffness);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$a` | number | length squared | cross-section area | finite, more than 0 |
| `$start` | array reference of 2 numbers | length | start point [x, y] | finite, not the same as end |
| `$end` | array reference of 2 numbers | length | end point [x, y] | finite, not the same as start |

- **Result:** array reference of 16 numbers, row by row. A 4 by 4 table in the order `[x1, y1, x2, y2]`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `truss_global_stiffness_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(truss_global_stiffness);

my $r = truss_global_stiffness( 200000.0, 0.01, [ 0, 0 ], [ 3, 4 ] );
print "row 0: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r}[ 0 .. 3 ] ), "\n";
```

```text
row 0: 144.0000 192.0000 -144.0000 -192.0000
```

- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.

### `frame_local_geometric_stiffness`

**In plain words:** Tells you how an axial force changes the stiffness of one beam, in the axes of the beam. A pull makes the beam stiffer. A push makes it softer. Use it for second-order work.

- **Call:** `Math::RiceMath::Frame::frame_local_geometric_stiffness( $n, $l )` (import it with `use Math::RiceMath::Frame qw(frame_local_geometric_stiffness);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | number | force | axial force of the member (a pull is positive) | finite |
| `$l` | number | length | member length | finite, more than 0 |

- **Result:** array reference of 36 numbers, row by row. A 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `n` is not finite, `l` is not finite or not more than 0, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `frame_local_geometric_stiffness_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(frame_local_geometric_stiffness);

my $r = frame_local_geometric_stiffness( 100.0, 4.0 );
print "row 0: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r}[ 0 .. 5 ] ), "\n";
```

```text
row 0: 0.0000 0.0000 0.0000 0.0000 0.0000 0.0000
```

- **Method:** It builds the standard geometric stiffness table of a beam from the axial force `n` and the length `l`.

### `frame_global_geometric_stiffness`

**In plain words:** Tells you how an axial force changes the stiffness of one beam that lies at any angle. You give the two end points of the beam.

- **Call:** `Math::RiceMath::Frame::frame_global_geometric_stiffness( $n, $start, $end )` (import it with `use Math::RiceMath::Frame qw(frame_global_geometric_stiffness);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | number | force | axial force of the member (a pull is positive) | finite |
| `$start` | array reference of 2 numbers | length | start point [x, y] | finite, not the same as end |
| `$end` | array reference of 2 numbers | length | end point [x, y] | finite, not the same as start |

- **Result:** array reference of 36 numbers, row by row. A 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `n` is not finite, a point is not finite, the two points are the same, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `frame_global_geometric_stiffness_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(frame_global_geometric_stiffness);

my $r = frame_global_geometric_stiffness( 100.0, [ 0, 0 ], [ 3, 4 ] );
print "row 0: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r}[ 0 .. 5 ] ), "\n";
```

```text
row 0: 15.3600 -11.5200 -8.0000 -15.3600 11.5200 -8.0000
```

- **Method:** It builds the local geometric table and turns it into global axes with the angle of the beam.

### `fef_uniform`

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.

- **Call:** `Math::RiceMath::Frame::fef_uniform( $w, $l )` (import it with `use Math::RiceMath::Frame qw(fef_uniform);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$w` | number | force per length | even transverse load | finite |
| `$l` | number | length | member length | finite, more than 0 |

- **Result:** array reference of 6 numbers. Six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `w` is not finite, `l` is not finite or not more than 0, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `fef_uniform_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(fef_uniform);

my $r = fef_uniform( -10.0, 4.0 );
print "end forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
end forces: 0.0000 20.0000 13.3333 0.0000 20.0000 -13.3333
```

- **Method:** It uses the closed formula for a beam with both ends held.

### `fef_partial_uniform`

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.

- **Call:** `Math::RiceMath::Frame::fef_partial_uniform( $w, $a, $b, $l )` (import it with `use Math::RiceMath::Frame qw(fef_partial_uniform);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$w` | number | force per length | even transverse load | finite |
| `$a` | number | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `$b` | number | length | end of the load, measured from the start node | more than a, up to l |
| `$l` | number | length | member length | finite, more than 0 |

- **Result:** array reference of 6 numbers. Six end forces.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `fef_partial_uniform_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(fef_partial_uniform);

my $r = fef_partial_uniform( -10.0, 1.0, 3.0, 4.0 );
print "end forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
end forces: 0.0000 10.0000 9.1667 0.0000 10.0000 -9.1667
```

- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.

### `fef_point`

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.

- **Call:** `Math::RiceMath::Frame::fef_point( $p, $a, $l )` (import it with `use Math::RiceMath::Frame qw(fef_point);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$p` | number | force | force across the member | finite |
| `$a` | number | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `$l` | number | length | member length | finite, more than 0 |

- **Result:** array reference of 6 numbers. Six end forces.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `fef_point_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(fef_point);

my $r = fef_point( -20.0, 1.0, 4.0 );
print "end forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
end forces: 0.0000 16.8750 11.2500 0.0000 3.1250 -3.7500
```

- **Method:** It uses the beam shape functions at the place of the force.

### `fef_couple`

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.

- **Call:** `Math::RiceMath::Frame::fef_couple( $m, $a, $l )` (import it with `use Math::RiceMath::Frame qw(fef_couple);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$m` | number | force times length | moment | finite |
| `$a` | number | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `$l` | number | length | member length | finite, more than 0 |

- **Result:** array reference of 6 numbers. Six end forces.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `fef_couple_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(fef_couple);

my $r = fef_couple( 15.0, 1.0, 4.0 );
print "end forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
end forces: 0.0000 4.2188 -2.8125 0.0000 -4.2188 4.6875
```

- **Method:** It uses the slopes of the beam shape functions at the place of the moment.

### `ldlt_solve`

**In plain words:** Solves a small system of equations `A x = b` for the symmetric matrix `A`. The solvers use the same method.

- **Call:** `Math::RiceMath::Frame::ldlt_solve( $a, $b )` (import it with `use Math::RiceMath::Frame qw(ldlt_solve);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$a` | array reference of numbers | as the system | the matrix, row by row (only the lower part is read) | n * n numbers |
| `$b` | array reference of numbers | as the system | the right-hand side; the function replaces it with the answer | n numbers |

- **Result:** hash reference with the keys `a` and `b`. The answer replaces `b`. The matrix `a` holds the factors afterwards.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when the lists are too short, or a pivot is too small (error `Unstable`). The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::Unstable`: the model is a mechanism. The method `index` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `ldlt_solve_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(ldlt_solve);

my $a = [ 4, 1, 1, 3 ];
my $b = [ 1, 2 ];
my $r = ldlt_solve( $a, $b );
print "x: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{ $r->{b} } ), "\n";
```

```text
x: 0.0909 0.6364
```

- **Method:** It factors the matrix as L D Lᵀ (a dense LDLT factorization), then solves by substitution.

### `work_len`

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.

- **Call:** `Math::RiceMath::Frame::work_len( $n )` (import it with `use Math::RiceMath::Frame qw(work_len);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | integer | count | number of degrees of freedom | 0 or more; n * (n + 1) must fit the integer type |

- **Result:** integer. The number `n * (n + 1)`.
- **Errors:**
  - None. The function gives no error.
- **Single precision:** call `work_len_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(work_len);

my $r = work_len(6);
print "work numbers: ", $r, "\n";
```

```text
work numbers: 42
```

- **Method:** It multiplies `n` by `n + 1`.

### `check_slices`

**In plain words:** Checks that the work, movement and reaction lists are long enough for `n` degrees of freedom. Use it before you call a solver.

- **Call:** `Math::RiceMath::Frame::check_slices( $n, $work, $disp, $react )` (import it with `use Math::RiceMath::Frame qw(check_slices);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | integer | count | number of degrees of freedom | 0 or more; n * (n + 1) must fit the integer type |
| `$work` | array reference of numbers | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `$disp` | array reference of numbers | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `$react` | array reference of numbers | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** integer: `n`. Nothing when the lists fit.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `work` has fewer than `n * (n + 1)` numbers, or `disp` or `react` does not have exactly `n` numbers. The methods `field` and `reason` name the input and say why. Correct that input.
- **Single precision:** call `check_slices_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(check_slices);

my $r = check_slices( 6, [ (0) x 42 ], [ (0) x 6 ], [ (0) x 6 ] );
print "lists fit: ", ( $r == 6 ? 'true' : 'false' ), "\n";
```

```text
lists fit: true
```

- **Method:** It compares each length with `n * (n + 1)` for the work list, and with `n` for the others.

### `local_load`

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.

- **Call:** `Math::RiceMath::Frame::local_load( $qx, $qy, $start, $end )` (import it with `use Math::RiceMath::Frame qw(local_load);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$qx` | number | force per length | load in global X | finite |
| `$qy` | number | force per length | load in global Y | finite |
| `$start` | array reference of 2 numbers | length | start point [x, y] | finite, not the same as end |
| `$end` | array reference of 2 numbers | length | end point [x, y] | finite, not the same as start |

- **Result:** array reference of 2 numbers. Two numbers `[along, across]`, the load for each length in local axes.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `local_load_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(local_load);

my $r = local_load( 3.0, -10.0, [ 0, 0 ], [ 4, 0 ] );
print "along, across: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
along, across: 3.0000 -10.0000
```

- **Method:** It rotates the load by the angle of the member.

### `projected_load`

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.

- **Call:** `Math::RiceMath::Frame::projected_load( $qy, $start, $end )` (import it with `use Math::RiceMath::Frame qw(projected_load);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$qy` | number | force per length | load in global Y | finite |
| `$start` | array reference of 2 numbers | length | start point [x, y] | finite, not the same as end |
| `$end` | array reference of 2 numbers | length | end point [x, y] | finite, not the same as start |

- **Result:** array reference of 2 numbers. Two numbers `[along, across]`, the load for each member length in local axes.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `projected_load_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(projected_load);

my $r = projected_load( -2.0, [ 0, 0 ], [ 4, 3 ] );
print "along, across: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
along, across: -0.9600 -1.2800
```

- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.

### `released_local_stiffness`

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.

- **Call:** `Math::RiceMath::Frame::released_local_stiffness( $e, $a, $i, $l, $release )` (import it with `use Math::RiceMath::Frame qw(released_local_stiffness);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$a` | number | length squared | cross-section area | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$l` | number | length | member length | finite, more than 0 |
| `$release` | integer: 0 Neither, 1 Start, 2 End, 3 Both | none | which member ends are hinges | 0, 1, 2 or 3 |

- **Result:** array reference of 36 numbers, row by row. A 6 by 6 table in local axes. A hinged end carries no moment.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `released_local_stiffness_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(released_local_stiffness);

my $r = released_local_stiffness( 200000.0, 0.01, 0.0001, 4.0, 2 );
print "row 1: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r}[ 6 .. 11 ] ), "\n";
```

```text
row 1: 0.0000 0.9375 3.7500 0.0000 -0.9375 0.0000
```

- **Method:** It removes the turn of the hinged end from the full table by static condensation.

### `timoshenko_local_stiffness`

**In plain words:** Tells you how stiff one beam is when the beam can also bend by shear. Use it for a short, deep beam.

- **Call:** `Math::RiceMath::Frame::timoshenko_local_stiffness( $e, $g, $a, $a_shear, $i, $l )` (import it with `use Math::RiceMath::Frame qw(timoshenko_local_stiffness);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$g` | number | force per area | shear modulus | finite, more than 0 |
| `$a` | number | length squared | cross-section area | finite, more than 0 |
| `$a_shear` | number | length squared | shear area of the cross-section | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$l` | number | length | member length | finite, more than 0 |

- **Result:** array reference of 36 numbers, row by row. A 6 by 6 table in local axes, in the order `[u1, v1, turn1, u2, v2, turn2]`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `e`, `g`, `a`, `a_shear`, `i` or `l` is not finite or not more than 0, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `timoshenko_local_stiffness_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(timoshenko_local_stiffness);

my $r = timoshenko_local_stiffness( 200000.0, 80000.0, 0.01, 0.005, 0.0001, 4.0 );
print "row 1: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r}[ 6 .. 11 ] ), "\n";
```

```text
row 1: 0.0000 3.6145 7.2289 0.0000 -3.6145 7.2289
```

- **Method:** It builds the Timoshenko beam table from `EA/l`, the bending terms and the shear factor `12EI/(G·a_shear·l²)`.

### `timoshenko_global_stiffness`

**In plain words:** Tells you how stiff one shear-flexible beam is when it lies at any angle. You give the two end points.

- **Call:** `Math::RiceMath::Frame::timoshenko_global_stiffness( $e, $g, $a, $a_shear, $i, $start, $end )` (import it with `use Math::RiceMath::Frame qw(timoshenko_global_stiffness);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$g` | number | force per area | shear modulus | finite, more than 0 |
| `$a` | number | length squared | cross-section area | finite, more than 0 |
| `$a_shear` | number | length squared | shear area of the cross-section | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$start` | array reference of 2 numbers | length | start point [x, y] | finite, not the same as end |
| `$end` | array reference of 2 numbers | length | end point [x, y] | finite, not the same as start |

- **Result:** array reference of 36 numbers, row by row. A 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `e`, `g`, `a`, `a_shear` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `timoshenko_global_stiffness_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(timoshenko_global_stiffness);

my $r = timoshenko_global_stiffness( 200000.0, 80000.0, 0.01, 0.005, 0.0001, [ 0, 0 ], [ 3, 4 ] );
print "row 1: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r}[ 6 .. 11 ] ), "\n";
```

```text
row 1: 191.1000 256.6750 2.8125 -191.1000 -256.6750 2.8125
```

- **Method:** It builds the local Timoshenko table and turns it into global axes with the angle of the beam.

### `released_fixed_end`

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.

- **Call:** `Math::RiceMath::Frame::released_fixed_end( $l, $fef, $release )` (import it with `use Math::RiceMath::Frame qw(released_fixed_end);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$l` | number | length | member length | finite, more than 0 |
| `$fef` | array reference of 6 numbers | force and moment | six end forces from a fef function | all finite |
| `$release` | integer: 0 Neither, 1 Start, 2 End, 3 Both | none | which member ends are hinges | 0, 1, 2 or 3 |

- **Result:** array reference of 6 numbers. Six end forces for the member with the hinge.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `released_fixed_end_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(fef_uniform released_fixed_end);

my $fef = fef_uniform( -10.0, 4.0 );
my $r = released_fixed_end( 4.0, $fef, 1 );
print "end forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
end forces: 0.0000 15.0000 0.0000 0.0000 25.0000 -20.0000
```

- **Method:** It removes the moment of each hinged end by static condensation.

### `spring_local_stiffness`

**In plain words:** Tells you how stiff a beam is when each end sits in a rotation spring. A very stiff spring acts like a held end. A zero spring acts like a hinge.

- **Call:** `Math::RiceMath::Frame::spring_local_stiffness( $e, $a, $i, $l, $k1, $k2 )` (import it with `use Math::RiceMath::Frame qw(spring_local_stiffness);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$a` | number | length squared | cross-section area | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$l` | number | length | member length | finite, more than 0 |
| `$k1` | number | moment per radian | spring stiffness of the start end | finite, 0 or more |
| `$k2` | number | moment per radian | spring stiffness of the end end | finite, 0 or more |

- **Result:** array reference of 36 numbers, row by row. A 6 by 6 table in local axes.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `e`, `a`, `i` or `l` is not finite or not more than 0, `k1` or `k2` is not finite or is negative, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `spring_local_stiffness_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(spring_local_stiffness);

my $r = spring_local_stiffness( 200000.0, 0.01, 0.0001, 4.0, 500.0, 800.0 );
print "row 1: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r}[ 6 .. 11 ] ), "\n";
```

```text
row 1: 0.0000 3.5758 7.1253 0.0000 -3.5758 7.1780
```

- **Method:** It condenses the turn of each end through its spring stiffness (static condensation).

### `spring_fixed_end`

**In plain words:** Changes the end forces of a load when the member ends sit in rotation springs. Use it after one of the `fef_` functions.

- **Call:** `Math::RiceMath::Frame::spring_fixed_end( $e, $i, $l, $k1, $k2, $fef )` (import it with `use Math::RiceMath::Frame qw(spring_fixed_end);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$l` | number | length | member length | finite, more than 0 |
| `$k1` | number | moment per radian | spring stiffness of the start end | finite, 0 or more |
| `$k2` | number | moment per radian | spring stiffness of the end end | finite, 0 or more |
| `$fef` | array reference of 6 numbers | force and moment | six end forces from a fef function | all finite |

- **Result:** array reference of 6 numbers. Six end forces for the member with springs.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `e`, `i` or `l` is not finite or not more than 0, `k1` or `k2` is not finite or is negative, a value of `fef` is not finite, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `spring_fixed_end_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(fef_uniform spring_fixed_end);

my $fef = fef_uniform( -10.0, 4.0 );
my $r = spring_fixed_end( 200000.0, 0.0001, 4.0, 500.0, 800.0, $fef );
print "end forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
end forces: 0.0000 19.9296 12.9799 0.0000 20.0704 -13.2614
```

- **Method:** It condenses the end turns through the spring stiffness, as `spring_local_stiffness` does.

### `fef_thermal`

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.

- **Call:** `Math::RiceMath::Frame::fef_thermal( $e, $a, $i, $alpha, $dt, $dt_grad, $depth )` (import it with `use Math::RiceMath::Frame qw(fef_thermal);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$a` | number | length squared | cross-section area | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$alpha` | number | 1 per degree of temperature | expansion for each degree of temperature | finite |
| `$dt` | number | degrees of temperature | change of temperature of the whole member | finite |
| `$dt_grad` | number | degrees of temperature | top temperature minus bottom temperature | finite |
| `$depth` | number | length | height of the cross-section | finite, more than 0 |

- **Result:** array reference of 6 numbers. Six end forces in local axes: an axial pair and a moment pair.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dt_grad` is not finite, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `fef_thermal_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(fef_thermal);

my $r = fef_thermal( 200000.0, 0.01, 0.0001, 1.2e-05, 20.0, 5.0, 0.3 );
print "end forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
end forces: 0.4800 0.0000 -0.0040 -0.4800 0.0000 0.0040
```

- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.

### `fef_linear`

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.

- **Call:** `Math::RiceMath::Frame::fef_linear( $w1, $w2, $a, $b, $l )` (import it with `use Math::RiceMath::Frame qw(fef_linear);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$w1` | number | force per length | load at a | finite |
| `$w2` | number | force per length | load at b | finite |
| `$a` | number | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `$b` | number | length | end of the load, measured from the start node | more than a, up to l |
| `$l` | number | length | member length | finite, more than 0 |

- **Result:** array reference of 6 numbers. Six end forces.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `fef_linear_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(fef_linear);

my $r = fef_linear( 0.0, -12.0, 0.0, 4.0, 4.0 );
print "end forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
end forces: 0.0000 7.2000 6.4000 0.0000 16.8000 -9.6000
```

- **Method:** It integrates the straight-line load against the beam shape functions.

### `fef_axial_uniform`

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.

- **Call:** `Math::RiceMath::Frame::fef_axial_uniform( $n, $l )` (import it with `use Math::RiceMath::Frame qw(fef_axial_uniform);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n` | number | force per length | even load along the member axis | finite |
| `$l` | number | length | member length | finite, more than 0 |

- **Result:** array reference of 6 numbers. Six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `n` is not finite, `l` is not finite or not more than 0, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `fef_axial_uniform_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(fef_axial_uniform);

my $r = fef_axial_uniform( 2.0, 4.0 );
print "end forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
end forces: -4.0000 0.0000 0.0000 -4.0000 0.0000 0.0000
```

- **Method:** It shares the total load `n·l` equally between the two ends.

### `fef_axial_point`

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.

- **Call:** `Math::RiceMath::Frame::fef_axial_point( $p, $a, $l )` (import it with `use Math::RiceMath::Frame qw(fef_axial_point);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$p` | number | force | force along the member | finite |
| `$a` | number | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `$l` | number | length | member length | finite, more than 0 |

- **Result:** array reference of 6 numbers. Six end forces. Only the two axial values are not zero.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `fef_axial_point_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(fef_axial_point);

my $r = fef_axial_point( 8.0, 1.0, 4.0 );
print "end forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
end forces: -6.0000 0.0000 0.0000 -2.0000 0.0000 0.0000
```

- **Method:** It shares the force between the two ends in the ratio of the distances.

### `frame_solve`

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.

- **Call:** `Math::RiceMath::Frame::frame_solve( $frame, $work, $disp, $react )` (import it with `use Math::RiceMath::Frame qw(frame_solve);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$frame` | hash reference (the model) | model | the frame model | must pass the model check |
| `$work` | array reference of numbers | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `$disp` | array reference of numbers | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `$react` | array reference of numbers | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** nothing (`undef`). `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `Math::RiceMath::Frame::Error::Unstable`: the model is a mechanism. The method `index` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `frame_solve_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(frame_solve);

my $model = {
    nodes    => [ [ 0, 0 ], [ 4, 0 ] ],
    members  => [ [ 0, 1, 200000000, 0.004, 8e-05, 0 ] ],
    supports => [ [ 0, 1, 1, 1, 0, 0, 0 ] ],
    loads    => [ [ 1, 0, -10, 5 ] ],
};
my @disp  = (0) x 6;
my @react = (0) x 6;
my @work  = (0) x 42;
frame_solve( $model, \@work, \@disp, \@react );
print "displacements: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @disp ), "\n";
print "reactions: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @react ), "\n";
```

```text
displacements: 0.0000 0.0000 0.0000 0.0000 -0.0108 -0.0037
reactions: 0.0000 10.0000 35.0000 0.0000 0.0000 0.0000
```

- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.

### `member_end_forces`

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.

- **Call:** `Math::RiceMath::Frame::member_end_forces( $frame, $disp, $out )` (import it with `use Math::RiceMath::Frame qw(member_end_forces);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$frame` | hash reference (the model) | model | the frame model | must pass the model check |
| `$disp` | array reference of numbers | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `$out` | array reference of numbers | force | list that the function fills | one number (or row) for each bar or member |

- **Result:** nothing (`undef`). Each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `member_end_forces_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(frame_solve member_end_forces);

my $model = {
    nodes    => [ [ 0, 0 ], [ 4, 0 ] ],
    members  => [ [ 0, 1, 200000000, 0.004, 8e-05, 0 ] ],
    supports => [ [ 0, 1, 1, 1, 0, 0, 0 ] ],
    loads    => [ [ 1, 0, -10, 5 ] ],
};
my @disp  = (0) x 6;
my @react = (0) x 6;
my @work  = (0) x 42;
frame_solve( $model, \@work, \@disp, \@react );
my @out = (0) x 6;
member_end_forces( $model, \@disp, \@out );
print "N1 V1 M1 N2 V2 M2: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @out ), "\n";
```

```text
N1 V1 M1 N2 V2 M2: 0.0000 10.0000 35.0000 0.0000 -10.0000 5.0000
```

- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.

### `frame_solve_with_axial`

**In plain words:** Tells you how a frame moves when you give the axial force of each member. A pull makes the frame stiffer. A push makes it softer.

- **Call:** `Math::RiceMath::Frame::frame_solve_with_axial( $frame, $axial, $work, $disp, $react )` (import it with `use Math::RiceMath::Frame qw(frame_solve_with_axial);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$frame` | hash reference (the model) | model | the frame model | must pass the model check |
| `$axial` | array reference of numbers | force | axial force of each member | one finite number for each member |
| `$work` | array reference of numbers | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `$disp` | array reference of numbers | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `$react` | array reference of numbers | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** nothing (`undef`). `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when the model is not valid, a list has the wrong length, an axial force is not finite, the frame is a mechanism (error `Unstable`), or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `Math::RiceMath::Frame::Error::Unstable`: the model is a mechanism. The method `index` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `frame_solve_with_axial_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(frame_solve_with_axial);

my $model = {
    nodes    => [ [ 0, 0 ], [ 4, 0 ] ],
    members  => [ [ 0, 1, 200000000, 0.004, 8e-05, 0 ] ],
    supports => [ [ 0, 1, 1, 1, 0, 0, 0 ] ],
    loads    => [ [ 1, 0, -10, 5 ] ],
};
my @disp  = (0) x 6;
my @react = (0) x 6;
my @work  = (0) x 42;
my @axial = (50);
frame_solve_with_axial( $model, \@axial, \@work, \@disp, \@react );
print "displacements: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @disp ), "\n";
print "reactions: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @react ), "\n";
```

```text
displacements: 0.0000 0.0000 0.0000 0.0000 -0.0106 -0.0037
reactions: 0.0000 10.0000 34.4689 0.0000 0.0000 0.0000
```

- **Method:** It adds the geometric stiffness of each member to the stiffness matrix, then solves `K u = P` as `frame_solve` does.

### `frame_solve_p_delta`

**In plain words:** Tells you how a frame moves when its own axial forces change its stiffness. The function repeats the solve until the axial forces stop changing.

- **Call:** `Math::RiceMath::Frame::frame_solve_p_delta( $frame, $max_iter, $tol, $axial, $work, $disp, $react )` (import it with `use Math::RiceMath::Frame qw(frame_solve_p_delta);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$frame` | hash reference (the model) | model | the frame model | must pass the model check |
| `$max_iter` | integer | count | most number of rounds | more than 0 |
| `$tol` | number | as the movements | stop limit for the change between rounds | finite, more than 0 |
| `$axial` | array reference of numbers | force | axial force of each member | one finite number for each member |
| `$work` | array reference of numbers | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `$disp` | array reference of numbers | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `$react` | array reference of numbers | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** integer (the number of rounds). The number of rounds that it used. `axial` holds the final axial force of each member. `disp` and `react` hold the answer.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when the model is not valid, a list has the wrong length, `max_iter` is not more than 0, `tol` is not finite or not more than 0, the frame is a mechanism (error `Unstable`), or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `Math::RiceMath::Frame::Error::Unstable`: the model is a mechanism. The method `index` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `frame_solve_p_delta_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(frame_solve_p_delta);

my $model = {
    nodes    => [ [ 0, 0 ], [ 4, 0 ] ],
    members  => [ [ 0, 1, 200000000, 0.004, 8e-05, 0 ] ],
    supports => [ [ 0, 1, 1, 1, 0, 0, 0 ] ],
    loads    => [ [ 1, 0, -10, 5 ] ],
};
my @disp  = (0) x 6;
my @react = (0) x 6;
my @work  = (0) x 42;
my @axial = (0);
my $r = frame_solve_p_delta( $model, 20, 1e-9, \@axial, \@work, \@disp, \@react );
print "rounds: ", $r, "\n";
print "displacements: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @disp ), "\n";
```

```text
rounds: 2
displacements: 0.0000 0.0000 0.0000 0.0000 -0.0108 -0.0037
```

- **Method:** It solves, finds the axial force of each member, adds the geometric stiffness, and repeats until the change is below `tol`.

### `frame_solve_prescribed`

**In plain words:** Tells you how a frame behaves when a support moves by a known amount, for example a support that settles.

- **Call:** `Math::RiceMath::Frame::frame_solve_prescribed( $frame, $prescribed, $work, $disp, $react )` (import it with `use Math::RiceMath::Frame qw(frame_solve_prescribed);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$frame` | hash reference (the model) | model | the frame model | must pass the model check |
| `$prescribed` | array reference of numbers | length and radian | imposed movement of each degree of freedom | one number for each degree of freedom; not zero only at a fixed component |
| `$work` | array reference of numbers | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `$disp` | array reference of numbers | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `$react` | array reference of numbers | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** nothing (`undef`). `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when the model is not valid, a list has the wrong length, a value is not finite, a value is not zero at a component that is not fixed, the frame is a mechanism (error `Unstable`), or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `Math::RiceMath::Frame::Error::Unstable`: the model is a mechanism. The method `index` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `frame_solve_prescribed_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(frame_solve_prescribed);

my $model = {
    nodes    => [ [ 0, 0 ], [ 4, 0 ] ],
    members  => [ [ 0, 1, 200000000, 0.004, 8e-05, 0 ] ],
    supports => [ [ 0, 1, 1, 1, 0, 0, 0 ] ],
    loads    => [ [ 1, 0, -10, 5 ] ],
};
my @disp  = (0) x 6;
my @react = (0) x 6;
my @work  = (0) x 42;
my @prescribed = ( 0, -0.01, 0, 0, 0, 0 );
frame_solve_prescribed( $model, \@prescribed, \@work, \@disp, \@react );
print "displacements: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @disp ), "\n";
print "reactions: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @react ), "\n";
```

```text
displacements: 0.0000 -0.0100 0.0000 0.0000 -0.0208 -0.0037
reactions: 0.0000 10.0000 35.0000 0.0000 0.0000 0.0000
```

- **Method:** It moves the known part of the movement to the right side of `K u = P` and solves for the rest.

### `truss_solve`

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.

- **Call:** `Math::RiceMath::Frame::truss_solve( $truss, $work, $disp, $react )` (import it with `use Math::RiceMath::Frame qw(truss_solve);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$truss` | hash reference (the model) | model | the truss model | must pass the model check |
| `$work` | array reference of numbers | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `$disp` | array reference of numbers | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `$react` | array reference of numbers | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** nothing (`undef`). `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `Math::RiceMath::Frame::Error::Unstable`: the model is a mechanism. The method `index` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `truss_solve_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(truss_solve);

my $model = {
    nodes    => [ [ 0, 0 ], [ 3, 0 ], [ 3, 4 ] ],
    bars     => [ [ 0, 1, 200000000, 0.002 ], [ 1, 2, 200000000, 0.002 ], [ 0, 2, 200000000, 0.002 ] ],
    supports => [ [ 0, 1, 1, 0, 0, 0, 0 ], [ 1, 0, 1, 0, 0, 0, 0 ] ],
    loads    => [ [ 2, 10, 0, 0 ] ],
};
my @disp  = (0) x 6;
my @react = (0) x 6;
my @work  = (0) x 42;
truss_solve( $model, \@work, \@disp, \@react );
print "displacements: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @disp ), "\n";
print "reactions: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @react ), "\n";
```

```text
displacements: 0.0000 0.0000 0.0000 0.0000 0.0005 -0.0001
reactions: -10.0000 -13.3333 0.0000 13.3333 0.0000 0.0000
```

- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.

### `bar_forces`

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.

- **Call:** `Math::RiceMath::Frame::bar_forces( $truss, $disp, $out )` (import it with `use Math::RiceMath::Frame qw(bar_forces);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$truss` | hash reference (the model) | model | the truss model | must pass the model check |
| `$disp` | array reference of numbers | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `$out` | array reference of numbers | force | list that the function fills | one number (or row) for each bar or member |

- **Result:** nothing (`undef`). `out` holds the axial force of each bar. A pull is positive.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `bar_forces_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(bar_forces truss_solve);

my $model = {
    nodes    => [ [ 0, 0 ], [ 3, 0 ], [ 3, 4 ] ],
    bars     => [ [ 0, 1, 200000000, 0.002 ], [ 1, 2, 200000000, 0.002 ], [ 0, 2, 200000000, 0.002 ] ],
    supports => [ [ 0, 1, 1, 0, 0, 0, 0 ], [ 1, 0, 1, 0, 0, 0, 0 ] ],
    loads    => [ [ 2, 10, 0, 0 ] ],
};
my @disp  = (0) x 6;
my @react = (0) x 6;
my @work  = (0) x 42;
truss_solve( $model, \@work, \@disp, \@react );
my @out = (0) x 3;
bar_forces( $model, \@disp, \@out );
print "bar forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @out ), "\n";
```

```text
bar forces: 0.0000 -13.3333 16.6667
```

- **Method:** It multiplies the stiffness of each bar by the change of its length.

### `truss_solve_imposed`

**In plain words:** Tells you how a truss moves when some bars have an imposed strain (for example from heat) or when a support moves by a known amount.

- **Call:** `Math::RiceMath::Frame::truss_solve_imposed( $truss, $strain, $prescribed, $work, $disp, $react )` (import it with `use Math::RiceMath::Frame qw(truss_solve_imposed);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$truss` | hash reference (the model) | model | the truss model | must pass the model check |
| `$strain` | array reference of numbers | none | imposed strain of each bar (a longer bar is positive) | one finite number for each bar |
| `$prescribed` | array reference of numbers | length and radian | imposed movement of each degree of freedom | one number for each degree of freedom; not zero only at a fixed component |
| `$work` | array reference of numbers | as the system | work list that the solver uses | at least n * (n + 1) numbers |
| `$disp` | array reference of numbers | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `$react` | array reference of numbers | force and moment | support force at each degree of freedom (the function fills it) | one number for each degree of freedom |

- **Result:** nothing (`undef`). `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when the model is not valid, a list has the wrong length, a value is not finite, a movement is not zero at a component that is not fixed, the truss is a mechanism (error `Unstable`), or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
  - `Math::RiceMath::Frame::Error::Unstable`: the model is a mechanism. The method `index` gives the degree of freedom that failed. Add supports or members.
- **Single precision:** call `truss_solve_imposed_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(truss_solve_imposed);

my $model = {
    nodes    => [ [ 0, 0 ], [ 3, 0 ], [ 3, 4 ] ],
    bars     => [ [ 0, 1, 200000000, 0.002 ], [ 1, 2, 200000000, 0.002 ], [ 0, 2, 200000000, 0.002 ] ],
    supports => [ [ 0, 1, 1, 0, 0, 0, 0 ], [ 1, 0, 1, 0, 0, 0, 0 ] ],
    loads    => [ [ 2, 10, 0, 0 ] ],
};
my @disp  = (0) x 6;
my @react = (0) x 6;
my @work  = (0) x 42;
my @strain     = ( 1e-05, 0, 0 );
my @prescribed = (0) x 6;
truss_solve_imposed( $model, \@strain, \@prescribed, \@work, \@disp, \@react );
print "displacements: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @disp ), "\n";
print "reactions: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @react ), "\n";
```

```text
displacements: 0.0000 0.0000 0.0000 0.0000 0.0005 -0.0001
reactions: -10.0000 -13.3333 0.0000 13.3333 0.0000 0.0000
```

- **Method:** It turns each imposed strain into an equal load `E·A·strain` and solves `K u = P` with the known movements moved to the right side.

### `bar_forces_imposed`

**In plain words:** Tells you the pull or push in each bar of a truss that you solved with an imposed strain. The strain itself does not count as a force.

- **Call:** `Math::RiceMath::Frame::bar_forces_imposed( $truss, $strain, $disp, $out )` (import it with `use Math::RiceMath::Frame qw(bar_forces_imposed);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$truss` | hash reference (the model) | model | the truss model | must pass the model check |
| `$strain` | array reference of numbers | none | imposed strain of each bar (a longer bar is positive) | one finite number for each bar |
| `$disp` | array reference of numbers | length and radian | movement of each degree of freedom | one number for each degree of freedom |
| `$out` | array reference of numbers | force | list that the function fills | one number (or row) for each bar or member |

- **Result:** nothing (`undef`). `out` holds the axial force of each bar. A pull is positive.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when the model is not valid, a list has the wrong length, a value is not finite, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `bar_forces_imposed_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(bar_forces_imposed truss_solve_imposed);

my $model = {
    nodes    => [ [ 0, 0 ], [ 3, 0 ], [ 3, 4 ] ],
    bars     => [ [ 0, 1, 200000000, 0.002 ], [ 1, 2, 200000000, 0.002 ], [ 0, 2, 200000000, 0.002 ] ],
    supports => [ [ 0, 1, 1, 0, 0, 0, 0 ], [ 1, 0, 1, 0, 0, 0, 0 ] ],
    loads    => [ [ 2, 10, 0, 0 ] ],
};
my @disp  = (0) x 6;
my @react = (0) x 6;
my @work  = (0) x 42;
my @strain = ( 1e-05, 0, 0 );
truss_solve_imposed( $model, \@strain, [ (0) x 6 ], \@work, \@disp, \@react );
my @out = (0) x 3;
bar_forces_imposed( $model, \@strain, \@disp, \@out );
print "bar forces: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @out ), "\n";
```

```text
bar forces: 0.0000 -13.3333 16.6667
```

- **Method:** It gives `bar_forces` minus `E·A·strain` for each bar.

### `section_forces`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.

- **Call:** `Math::RiceMath::Frame::section_forces( $q, $w, $n, $l, $x )` (import it with `use Math::RiceMath::Frame qw(section_forces);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$q` | array reference of 6 numbers | force and moment | six end forces from member_end_forces | all finite |
| `$w` | number | force per length | even transverse load | finite |
| `$n` | number | force per length | even load along the member axis | finite |
| `$l` | number | length | member length | finite, more than 0 |
| `$x` | number | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** array reference of 3 numbers. Three numbers `[N, V, M]` at `x`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `section_forces_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(section_forces);

my $r = section_forces( [ 0, 20, 13.3333333333, 0, 20, -13.3333333333 ], -10.0, 0.0, 4.0, 2.0 );
print "N, V, M: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
N, V, M: 0.0000 0.0000 6.6667
```

- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.

### `section_deflection`

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.

- **Call:** `Math::RiceMath::Frame::section_deflection( $d, $e, $i, $w, $l, $x )` (import it with `use Math::RiceMath::Frame qw(section_deflection);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | array reference of 6 numbers | length and radian | six end movements in local axes | all finite |
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$w` | number | force per length | even transverse load | finite |
| `$l` | number | length | member length | finite, more than 0 |
| `$x` | number | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** array reference of 2 numbers. Two numbers `[u, v]`: the movement along the member and across it at `x`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `section_deflection_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(section_deflection);

my $r = section_deflection( [ 0, 0, 0, 0, -0.01, -0.004 ], 200000.0, 0.0001, -10.0, 4.0, 2.0 );
print "u, v: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
u, v: 0.0000 -0.3363
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.

### `section_forces_point`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member that carries one point force. Use it to find the largest moment.

- **Call:** `Math::RiceMath::Frame::section_forces_point( $q, $p, $a, $l, $x )` (import it with `use Math::RiceMath::Frame qw(section_forces_point);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$q` | array reference of 6 numbers | force and moment | six end forces from member_end_forces | all finite |
| `$p` | number | force | force across the member | finite |
| `$a` | number | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `$l` | number | length | member length | finite, more than 0 |
| `$x` | number | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** array reference of 3 numbers. Three numbers `[N, V, M]` at `x`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when a value of `q` or `p` is not finite, `l` is not finite or not more than 0, `a` or `x` is outside 0 to `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `section_forces_point_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(section_forces_point);

my $r = section_forces_point( [ 0, 15, 10, 0, 5, -5 ], -20.0, 1.0, 4.0, 2.0 );
print "N, V, M: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
N, V, M: 0.0000 -5.0000 0.0000
```

- **Method:** It starts from the forces at the start end and adds the effect of the point force when `x` is past its place.

### `section_forces_linear`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member that carries a load that grows or falls in a straight line.

- **Call:** `Math::RiceMath::Frame::section_forces_linear( $q, $w1, $w2, $a, $b, $l, $x )` (import it with `use Math::RiceMath::Frame qw(section_forces_linear);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$q` | array reference of 6 numbers | force and moment | six end forces from member_end_forces | all finite |
| `$w1` | number | force per length | load at a | finite |
| `$w2` | number | force per length | load at b | finite |
| `$a` | number | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `$b` | number | length | end of the load, measured from the start node | more than a, up to l |
| `$l` | number | length | member length | finite, more than 0 |
| `$x` | number | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** array reference of 3 numbers. Three numbers `[N, V, M]` at `x`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when a value of `q`, `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` or `b` does not fit 0 <= a < b <= l, `x` is outside 0 to `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `section_forces_linear_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(section_forces_linear);

my $r = section_forces_linear( [ 0, 12, 8, 0, 12, -8 ], 0.0, -12.0, 0.0, 4.0, 4.0, 2.0 );
print "N, V, M: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
N, V, M: 0.0000 6.0000 12.0000
```

- **Method:** It starts from the forces at the start end and adds the integral of the straight-line load up to `x`.

### `section_forces_couple`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member that carries one turning force (a couple). The moment jumps at the place of the couple.

- **Call:** `Math::RiceMath::Frame::section_forces_couple( $q, $m, $a, $l, $x )` (import it with `use Math::RiceMath::Frame qw(section_forces_couple);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$q` | array reference of 6 numbers | force and moment | six end forces from member_end_forces | all finite |
| `$m` | number | force times length | moment | finite |
| `$a` | number | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `$l` | number | length | member length | finite, more than 0 |
| `$x` | number | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** array reference of 3 numbers. Three numbers `[N, V, M]` at `x`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when a value of `q` or `m` is not finite, `l` is not finite or not more than 0, `a` or `x` is outside 0 to `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `section_forces_couple_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(section_forces_couple);

my $r = section_forces_couple( [ 0, 3, 2, 0, -3, 1 ], 15.0, 1.0, 4.0, 2.0 );
print "N, V, M: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
N, V, M: 0.0000 3.0000 -11.0000
```

- **Method:** It starts from the forces at the start end and adds the jump of the couple when `x` is past its place.

### `section_deflection_point`

**In plain words:** Tells you how far a member bends at one place when it carries one point force.

- **Call:** `Math::RiceMath::Frame::section_deflection_point( $d, $e, $i, $p, $a, $l, $x )` (import it with `use Math::RiceMath::Frame qw(section_deflection_point);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | array reference of 6 numbers | length and radian | six end movements in local axes | all finite |
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$p` | number | force | force across the member | finite |
| `$a` | number | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `$l` | number | length | member length | finite, more than 0 |
| `$x` | number | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** array reference of 2 numbers. Two numbers `[u, v]`: the movement along the member and across it at `x`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when a value of `d` or `p` is not finite, `e`, `i` or `l` is not finite or not more than 0, `a` or `x` is outside 0 to `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `section_deflection_point_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(section_deflection_point);

my $r = section_deflection_point( [ 0, 0, 0, 0, -0.01, -0.004 ], 200000.0, 0.0001, -20.0, 1.0, 4.0, 2.0 );
print "u, v: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
u, v: 0.0000 -0.1697
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the point force.

### `section_deflection_couple`

**In plain words:** Tells you how far a member bends at one place when it carries one turning force (a couple).

- **Call:** `Math::RiceMath::Frame::section_deflection_couple( $d, $e, $i, $m, $a, $l, $x )` (import it with `use Math::RiceMath::Frame qw(section_deflection_couple);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | array reference of 6 numbers | length and radian | six end movements in local axes | all finite |
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$m` | number | force times length | moment | finite |
| `$a` | number | length | place (or start of the load), measured from the start node | finite, from 0 to l |
| `$l` | number | length | member length | finite, more than 0 |
| `$x` | number | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** array reference of 2 numbers. Two numbers `[u, v]`: the movement along the member and across it at `x`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when a value of `d` or `m` is not finite, `e`, `i` or `l` is not finite or not more than 0, `a` or `x` is outside 0 to `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `section_deflection_couple_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(section_deflection_couple);

my $r = section_deflection_couple( [ 0, 0, 0, 0, -0.01, -0.004 ], 200000.0, 0.0001, 15.0, 1.0, 4.0, 2.0 );
print "u, v: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
u, v: 0.0000 0.1845
```

- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the couple.

### `section_deflection_linear`

**In plain words:** Tells you how far a member bends at one place when it carries a load that grows or falls in a straight line.

- **Call:** `Math::RiceMath::Frame::section_deflection_linear( $d, $e, $i, $load, $l, $x )` (import it with `use Math::RiceMath::Frame qw(section_deflection_linear);`)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | array reference of 6 numbers | length and radian | six end movements in local axes | all finite |
| `$e` | number | force per area | modulus of elasticity | finite, more than 0 |
| `$i` | number | length to the 4th power | second moment of area | finite, more than 0 |
| `$load` | array reference `[w1, w2, a, b]` | force per length and length | linear load: w1 at a, w2 at b | 0 <= a < b <= l |
| `$l` | number | length | member length | finite, more than 0 |
| `$x` | number | length | place along the member, measured from the start node | finite, from 0 to l |

- **Result:** array reference of 2 numbers. Two numbers `[u, v]`: the movement along the member and across it at `x`.
- **Errors:**
  - `Math::RiceMath::Frame::Error::InvalidInput`: It fails when a value of `d` or of the load is not finite, `e`, `i` or `l` is not finite or not more than 0, the load does not fit 0 <= a < b <= l, `x` is outside 0 to `l`, or a result is not finite. The methods `field` and `reason` name the input and say why. Correct that input.
  - `Math::RiceMath::Frame::Error::NoValue`: the input is valid, but a result is too large to hold. Use smaller values or other units.
- **Single precision:** call `section_deflection_linear_f32` with the same arguments. It works in `f32`.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Frame qw(section_deflection_linear);

my $r = section_deflection_linear( [ 0, 0, 0, 0, -0.01, -0.004 ], 200000.0, 0.0001, [ 0, -12, 0, 4 ], 4.0, 2.0 );
print "u, v: ", join( q{ }, map { sprintf q{%.4f}, abs $_ < 5e-5 ? 0 : $_ } @{$r} ), "\n";
```

```text
u, v: 0.0000 -0.2030
```

- **Method:** It mixes the end movements with the beam shape functions and adds the double integral of the fixed-end moment divided by `E·I`.

## 3-D frame functions

These functions work on space members. Each has an `_f32` twin. The 3-D solver, P-Delta iteration and member end forces are not in the C library, so they are not in Perl.

| Function | Single precision | Call |
|---|---|---|
| `frame3d_rotation` | `frame3d_rotation_f32` | `frame3d_rotation( $start, $end, $up )` |
| `frame3d_local_stiffness` | `frame3d_local_stiffness_f32` | `frame3d_local_stiffness( $e, $g, $area, $iy, $iz, $j, $l )` |
| `frame3d_global_stiffness` | `frame3d_global_stiffness_f32` | `frame3d_global_stiffness( $e, $g, $area, $iy, $iz, $j, $start, $end, $up )` |
| `frame3d_amplify_p_delta_af` | `frame3d_amplify_p_delta_af_f32` | `frame3d_amplify_p_delta_af( $first_order, $p, $p_cr )` |
| `frame3d_combine` | `frame3d_combine_f32` | `frame3d_combine( $cases, $factors )` |

## Inclined supports and banded storage

Arrays are row order. Each call returns new data and leaves the inputs as they are. Errors are thrown as for the other functions.

### `inclined_rotation`

Gives the node rotation matrix as nine numbers in row order. cos^2 + sin^2 must be 1.

- **Call:** `Math::RiceMath::Frame::inclined_rotation( $cos, $sin )`
- **Single precision:** call `inclined_rotation_f32` with the same arguments. It works in `f32`.

### `inclined_restrain`

Rotates node $node (from 0) of the dense row-order system and fixes its local y movement. Returns a hash with new arrays k and f.

- **Call:** `Math::RiceMath::Frame::inclined_restrain( $k, $f, $node, $cos, $sin )`
- **Single precision:** call `inclined_restrain_f32` with the same arguments. It works in `f32`.

### `inclined_restore`

Returns a new array with the values of node $node turned back to global axes.

- **Call:** `Math::RiceMath::Frame::inclined_restore( $v, $node, $cos, $sin )`
- **Single precision:** call `inclined_restore_f32` with the same arguments. It works in `f32`.

### `half_bandwidth`

Gives the half-bandwidth of the symmetric n by n matrix in row order.

- **Call:** `Math::RiceMath::Frame::half_bandwidth( $a, $n )`
- **Single precision:** call `half_bandwidth_f32` with the same arguments. It works in `f32`.

### `band_from_dense`

Returns the lower band of the matrix, n * (bw + 1) numbers.

- **Call:** `Math::RiceMath::Frame::band_from_dense( $a, $n, $bw )`
- **Single precision:** call `band_from_dense_f32` with the same arguments. It works in `f32`.

### `band_ldlt_solve`

Solves the banded system. Returns a hash with new arrays band (the factors) and b (the solution).

- **Call:** `Math::RiceMath::Frame::band_ldlt_solve( $band, $bw, $b )`
- **Single precision:** call `band_ldlt_solve_f32` with the same arguments. It works in `f32`.

## Errors

A C status that is not zero makes the module throw an object. Its class is a subclass of `Math::RiceMath::Frame::Error`: `InvalidInput`, `Unstable`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`. Catch it with `eval`, and test it with `->isa`.

| Method | Meaning |
|---|---|
| `status` | the C status number |
| `kind`, `kind_name` | the kind of error, as a number and as a name |
| `field` | the name of the wrong input |
| `reason` | why the input is wrong |
| `position` | the place in the input (counting from 0), or `undef` |
| `expected`, `found` | the expected and the found length |
| `index` | the index, for example the degree of freedom that failed |
| `expected_value`, `found_value` | the expected and the found value |

The object turns into a message when you print it.

```perl
my $ok = eval { frame_local_stiffness( 0.0, 0.01, 0.0001, 4.0 ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::Frame::Error') ) {
    print $@->kind_name, "\n";
}
```

## Numbers with an uncertainty

Plain calls do not change: same arguments, same result, same bits.

Give a record `{ value => ..., std_dev => ... }` for any argument, mixed with plain numbers, in the order of the plain function. The result is a hash with `value`, `std_dev`, `gradient`, `warnings` and `unavailable`.

```perl
my $plain    = Math::RiceMath::Frame::fef_uniform( -10, 4 );
my $measured = Math::RiceMath::Frame::fef_uniform( { value => -10, std_dev => 0.5 }, 4 );
```

The inputs count as independent. If they are not, use `$measured->{gradient}` with your own correlation matrix. When an input plus or minus 2 standard deviations leaves its range, the result has the warning `near_limit` (it names the input) and the call uses `carp`. An output without a correct standard deviation is `undef`, and `unavailable` gives the reason. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`. An `Uncertain` object of the RiceMath uncertain library gives an error, because its correlations would be lost.

## Number types

A plain call works in `f64`. The twin with the ending `_f32` works in `f32`, for example `fef_uniform_f32`. Both take Perl numbers and return Perl numbers. A Perl number is an `f64`, so an `f32` result is rounded to `f32` first.

## Accuracy

The Perl module calls the C library of this repository, and the C library calls the Rust code. So a Perl result has the same bits as the Rust result.

The Rust library was compared with a reference that uses 60 digits. The validation report holds 42 lines (21 functions, in `f64` and `f32`) and 4802 compared results. The largest measured error is 6578, for `truss_solve`. The unit of this number is the smallest step of the number type, times the size of the values. It is not a percentage and it is not a promise for each model.

## Release notes

- **0.1.2 (newest).** The Perl module is on CPAN: `cpanm Math::RiceMath::Frame`. You can also build it from a checkout, as the Install section shows.
- The numbers come from the Rust library `ricemath-frame`. That library has the releases 0.1.1 and 0.1.0 (both 2026-12-08) on crates.io.

The full list of changes is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-frame/blob/main/CHANGELOG.d/_frame.md).

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-frame/issues).

## Technical notes

- The module calls the C library of `capi/` (see [c-api.md](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md)) with FFI::Platypus. No Perl code repeats the mechanics, so every number has the bits of the Rust core.
- The gate (`tools/gate.sh`) runs `perl -c` and `podchecker`, perlcritic at severity 3 with `perl/.perlcriticrc`, perltidy with `perl/.perltidyrc` (no change allowed), and `prove -I perl/lib -r perl/t`. A policy exception is written as `## no critic (Policy::Name) -- reason`. The reason is required.
- The test `perl/t/20-docs.t` runs the quick start script and compares its output with this page. The test `perl/t/22-functions.t` runs every function example of this page and compares its output. The test `perl/t/21-dist.t` builds the distribution in a temporary copy.

The batch functions are in the Rust library only.

Not in this language: fef_uniform_batch, fef_point_batch, fef_couple_batch, batch_kernel

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->

### Model validation

`frame_check` accepts the frame hash used by `frame_solve`; `truss_check` accepts
the truss hash used by `truss_solve`. Each returns `undef` on success and throws
`InvalidInput` with the core field and reason when model data is invalid. They
check nodes, connectivity, material values, supports and loads without solving
or testing stability. Use `frame_check($frame)` or `truss_check($truss)` before
preparing a solver workspace.
