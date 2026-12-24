# ricemath-frame for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#vb)

## What the library does
This library tells you how a structure of beams or bars bends and what forces it carries.
You describe the joints, the bars, the supports and the loads. The library tells you how far each
joint moves, what force each support gives, and what forces act inside each bar.
It only calculates forces and movements. It does not say if a design is safe. A qualified person
must check that.

A COBOL program calls the C library directly. There is no extra layer to learn.

## Install
You need these things:

- GnuCOBOL 3 or later (the `cobc` command).
- Rust, to build the C library, and a C compiler.

Get the source and build the library:

```sh
git clone https://github.com/ricemath/ricemath-frame
cd ricemath-frame
cargo build --release -p ricemath-frame-capi
```

Build your program with the static library:

```sh
cobc -x -free -fstatic-call -fno-gen-c-decl-static-call -I cobol/copybooks \
  -A -include -A cobol/include/callproto.h \
  -o beam cobol/examples/beam.cob \
  -L target/release -l:libricemath_frame_capi.a -ldl -lpthread -lm
./beam
```

Or use the shared library:

```sh
cobc -x -free -fstatic-call -fno-gen-c-decl-static-call -I cobol/copybooks \
  -A -include -A cobol/include/callproto.h \
  -o beam cobol/examples/beam.cob \
  -L target/release -lricemath_frame_capi
LD_LIBRARY_PATH=target/release ./beam
```

## One complete example
A 4 m beam is held fully at both ends. A load of 5 kN/m pushes down on it.
The program asks for the forces at the ends. Then it gives a length of zero, to show an error.
The program is in `cobol/examples/beam.cob`:

```cobol
*> A beam held at both ends: length 4 m, load 5 kN/m downward.
*> Units: kN and m.
IDENTIFICATION DIVISION.
PROGRAM-ID. beam.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCONST.
*> Uniform load 5 kN/m downward on a 4 m member.
01 LOAD-W     COMP-2 VALUE -5.
01 SPAN-L     COMP-2 VALUE 4.
01 END-FORCES.
   05 END-FORCE COMP-2 OCCURS 6.
01 DETAIL-AREA.
   COPY RMDETAIL REPLACING ==:P:== BY ==D==.
01 RC         BINARY-LONG SIGNED.
01 K          BINARY-LONG SIGNED.
01 SHOWN      PIC -(6)9.999.
01 STATUS-SHOWN PIC -(9)9.

PROCEDURE DIVISION.
MAIN.
    CALL "rm_frame_fef_uniform" USING BY VALUE LOAD-W SPAN-L
        BY REFERENCE END-FORCES DETAIL-AREA RETURNING RC
    IF RC NOT = RM-FRAME-OK
        DISPLAY "error " RC ": " D-REASON
        STOP RUN RETURNING 1
    END-IF
    DISPLAY "fixed end forces N1 V1 M1 N2 V2 M2:"
    PERFORM VARYING K FROM 1 BY 1 UNTIL K > 6
        COMPUTE SHOWN ROUNDED = END-FORCE(K)
        DISPLAY FUNCTION TRIM(SHOWN)
    END-PERFORM
    *> A length of zero is rejected: the program gets a status and goes on.
    MOVE 0 TO SPAN-L
    CALL "rm_frame_fef_uniform" USING BY VALUE LOAD-W SPAN-L
        BY REFERENCE END-FORCES DETAIL-AREA RETURNING RC
    MOVE RC TO STATUS-SHOWN
    DISPLAY "status for length 0: " FUNCTION TRIM(STATUS-SHOWN)
    STOP RUN RETURNING 0.
```

It prints:

<!-- expected output of cobol/examples/beam.cob -->
```text
fixed end forces N1 V1 M1 N2 V2 M2:
0.000
10.000
6.667
0.000
10.000
-6.667
status for length 0: 513
```

## How to pass values
The copybooks in `cobol/copybooks` describe the data of the C library.

| C type | COBOL | Pass |
|---|---|---|
| `double` | `COMP-2` | `BY VALUE` |
| `float` (names ending in `_f32`) | `COMP-1` | `BY VALUE` |
| `int32_t` | `BINARY-LONG SIGNED` | `BY VALUE` |
| `size_t` | `BINARY-DOUBLE UNSIGNED` | `BY VALUE` |
| arrays, structs and results | a table or a record | `BY REFERENCE` |
| `const char *` result | `USAGE POINTER` | `RETURNING` |

Compile with `-fno-gen-c-decl-static-call` and `-include cobol/include/callproto.h`, as the
commands above do. That header gives each function its C types. Without it, a `COMP-1` value
reaches the library as zero.

- `RMCONST.cpy` has the status codes and constants, such as `RM-FRAME-OK`.
- `RMDETAIL.cpy` is the error record.
- `RMBAR`, `RMMEMB`, `RMSUPP`, `RMNLOAD` and `RMMLOAD` are the rows of a model.
  `RMTRUSS` and `RMFRAME` are the models. The names ending in `F32` are for `float`.
- Use them like this: `COPY RMDETAIL REPLACING ==:P:== BY ==D==.`
- Node numbers and member numbers count from 0.
- A decimal number in a `VALUE` or `MOVE` can differ from the C number in its last digit.

Every function of the header can be called from COBOL. No function of the header takes a
callback, so you do not need a `PROCEDURE-POINTER`.

## How to read an error
Each function returns a number, the status. Get it with `RETURNING`.
`0` (`RM-FRAME-OK`) means success. Any other number means that the call was rejected.
Your program does not stop.

The status is `kind + 256 * (k + 1)`. Here `k` is the position of the bad argument, counted
from 0. The status `513` in the example is kind 1 (invalid input) at `k = 1`, the second
argument, which is the length. Call `rm_frame_error_kind` to get the kind alone.

| Kind | Meaning |
|---|---|
| 1 | an input is invalid |
| 2 | the structure is not held enough (it can move) |
| 3 | there is no finite result |
| 4 | a needed item was not given |
| 5 | the library had an internal failure |
| 6 | unknown error |

Give an error record as the last item to learn more. `D-REASON` and `D-FIELD` hold short texts.

## Functions
Use one system of units for all inputs, for example kN and m. The results are in the same system.
Angles and rotations are in radians.

For each function below, the COBOL call name is given. The C header
`capi/include/ricemath_frame.h` shows the order of the items. Names in the descriptions such as
`Frame::dofs` are from the Rust library: in COBOL you count the values yourself.
A function with a `float` form has the same name with `_f32` at the end.

## Setting up a model
### work_len
Call: `CALL "rm_frame_work_len"`

**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.
- **Inputs:** `n`, the count of degrees of freedom (a whole number, from `Truss::dofs` or `Frame::dofs`). `n * (n + 1)` must fit in the whole-number type.
- **Result:** the number `n * (n + 1)`.
- **It fails when:** it does not return an error. A very large `n` makes the number too big for the type.
- **Method:** It multiplies `n` by `n + 1`.

## Member stiffness
### frame_local_stiffness
Call: `CALL "rm_frame_frame_local_stiffness"`

**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.
- **Inputs:** `e` is the modulus of elasticity (force per area, more than 0). `a` is the cross-section area (more than 0). `i` is the second moment of area of the cross-section (length to the 4th power, more than 0). `l` is the length (more than 0). All values are finite and in consistent units.
- **Result:** a 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`).
- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.

### frame_global_stiffness
Call: `CALL "rm_frame_frame_global_stiffness"`

**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.
- **Inputs:** `e`, `a` and `i` as in `frame_local_stiffness` (more than 0). `start` and `end` are the end points `[x, y]` in length units. Both are finite and they are not the same point.
- **Result:** a 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **It fails when:** `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It builds the local table and turns it into global axes with the angle of the beam.

### truss_global_stiffness
Call: `CALL "rm_frame_truss_global_stiffness"`

**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.
- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `start` and `end` are the end points `[x, y]`, finite and different.
- **Result:** a 4 by 4 table in the order `[x1, y1, x2, y2]`.
- **It fails when:** `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.

### released_local_stiffness
Call: `CALL "rm_frame_released_local_stiffness"`

**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.
- **Inputs:** `e`, `a`, `i` and `l` as in `frame_local_stiffness`. `release` says which end is a hinge: `Neither`, `Start`, `End` or `Both`.
- **Result:** a 6 by 6 table in local axes. A hinged end carries no moment.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It removes the turn of the hinged end from the full table by static condensation.

## Loads on one member
### fef_uniform
Call: `CALL "rm_frame_fef_uniform"`

**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.
- **Inputs:** `w` is the load for each length (finite, force per length). `l` is the member length (more than 0).
- **Result:** six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It uses the closed formula for a beam with both ends held.

### fef_partial_uniform
Call: `CALL "rm_frame_fef_partial_uniform"`

**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.
- **Inputs:** `w` is the load for each length (finite). `a` is the start of the load, measured from the start node (from 0 to `l`). `b` is the end of the load, measured from the start node (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite.
- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.

### fef_point
Call: `CALL "rm_frame_fef_point"`

**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.
- **Inputs:** `p` is the force across the beam (finite, force). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It uses the beam shape functions at the place of the force.

### fef_couple
Call: `CALL "rm_frame_fef_couple"`

**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.
- **Inputs:** `m` is the moment (finite, force times length). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It uses the slopes of the beam shape functions at the place of the moment.

### fef_linear
Call: `CALL "rm_frame_fef_linear"`

**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.
- **Inputs:** `w1` is the load for each length at `a` (finite). `w2` is the load for each length at `b` (finite). `a` is the start of the load (from 0, less than `b`). `b` is the end of the load (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite.
- **Method:** It integrates the straight-line load against the beam shape functions.

### fef_axial_uniform
Call: `CALL "rm_frame_fef_axial_uniform"`

**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.
- **Inputs:** `n` is the load for each length along the member (finite). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign.
- **It fails when:** `n` is not finite, `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It shares the total load `n·l` equally between the two ends.

### fef_axial_point
Call: `CALL "rm_frame_fef_axial_point"`

**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.
- **Inputs:** `p` is the axial force (finite). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It shares the force between the two ends in the ratio of the distances.

### fef_thermal
Call: `CALL "rm_frame_fef_thermal"`

**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.
- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `i` is the second moment of area (more than 0). `alpha` is the expansion for each degree of temperature (finite). `dt` is the change of temperature of the whole member (finite). `dt_grad` is the top temperature minus the bottom temperature (finite). `depth` is the height of the cross-section (more than 0).
- **Result:** six end forces in local axes: an axial pair and a moment pair.
- **It fails when:** `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dt_grad` is not finite, or a result is not finite.
- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.

### released_fixed_end
Call: `CALL "rm_frame_released_fixed_end"`

**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.
- **Inputs:** `l` is the member length (more than 0). `fef` is the six end forces from a `fef_` function (all finite). `release` is `Neither`, `Start`, `End` or `Both`.
- **Result:** six end forces for the member with the hinge.
- **It fails when:** `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite.
- **Method:** It removes the moment of each hinged end by static condensation.

## Loads in other directions
### local_load
Call: `CALL "rm_frame_local_load"`

**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.
- **Inputs:** `qx` and `qy` are the load components for each member length in global X and Y (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each length in local axes.
- **It fails when:** `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It rotates the load by the angle of the member.

### projected_load
Call: `CALL "rm_frame_projected_load"`

**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.
- **Inputs:** `qy` is the vertical load for each horizontal length (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each member length in local axes.
- **It fails when:** `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.

## Solving a model
### truss_solve
Call: `CALL "rm_frame_truss_solve"`

**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.
- **Inputs:** `truss` is the model (see `Truss::check`). `work` is a list of at least `work_len(n)` numbers, where `n` is `Truss::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y]` for each node. Use consistent units.
- **Result:** `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite.
- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.

### bar_forces
Call: `CALL "rm_frame_bar_forces"`

**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.
- **Inputs:** `truss` is the model. `disp` is the result of `truss_solve` (exactly `Truss::dofs` numbers). `out` is a list that the function fills, one number for each bar.
- **Result:** `out` holds the axial force of each bar. A pull is positive.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable.
- **Method:** It multiplies the stiffness of each bar by the change of its length.

### frame_solve
Call: `CALL "rm_frame_frame_solve"`

**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.
- **Inputs:** `frame` is the model (see `Frame::check`). Member loads hold the end forces from the `fef_` functions. `work` is a list of at least `work_len(n)` numbers, where `n` is `Frame::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y, turn]` for each node.
- **Result:** `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite.
- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.

### member_end_forces
Call: `CALL "rm_frame_member_end_forces"`

**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.
- **Inputs:** `frame` is the model. `disp` is the result of `frame_solve` (exactly `Frame::dofs` numbers). `out` is a list of 6-number rows that the function fills, one row for each member.
- **Result:** each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite.
- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.

## Results along a member
### section_forces
Call: `CALL "rm_frame_section_forces"`

**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.
- **Inputs:** `q` is the six end forces of the member from `member_end_forces`. `w` is the even transverse load for each length on the member (finite). `n` is the even axial load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** three numbers `[N, V, M]` at `x`.
- **It fails when:** a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.
- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.

### section_deflection
Call: `CALL "rm_frame_section_deflection"`

**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.
- **Inputs:** `d` is the six end movements of the member in local axes. `e` is the modulus of elasticity (more than 0). `i` is the second moment of area (more than 0). `w` is the even transverse load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** two numbers `[u, v]`: the movement along the member and across it at `x`.
- **It fails when:** a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.
- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.

Not in this language: batch_kernel, fef_couple_batch, fef_point_batch, fef_uniform_batch

## More functions of the C library
Call each one as `CALL "rm_frame_` followed by the name and `"`. Units are your own system.
`x`, `a` and `l` are lengths, `e` and `g` are stiffness moduli, `a` or `area` is a section area
in the stiffness functions, and `i`, `iy`, `iz`, `j` are section values.

| Function | Inputs | Result |
|---|---|---|
| `error_kind` | a status | the kind of the status |
| `error_kind_name` | a status | the name of the kind, as C text |
| `version` | none | the version of the library, as C text |
| `section_forces_point` | 6 end forces, point load `p` at `a`, `l`, `x` | 3 forces at `x`: axial, shear, moment |
| `section_forces_linear` | 6 end forces, load from `w1` to `w2` between `a` and `b`, `l`, `x` | 3 forces at `x` |
| `section_forces_couple` | 6 end forces, couple `m` at `a`, `l`, `x` | 3 forces at `x` |
| `section_deflection_point` | 6 end movements, `e`, `i`, point load `p` at `a`, `l`, `x` | 2 movements at `x`: along and across |
| `section_deflection_couple` | 6 end movements, `e`, `i`, couple `m` at `a`, `l`, `x` | 2 movements at `x` |
| `section_deflection_linear` | 6 end movements, `e`, `i`, load `[w1, w2, a, b]`, `l`, `x` | 2 movements at `x` |
| `ldlt_solve` | a table `a` (n by n), its length, a list `b`, `n` | the solution of `a x = b`, in `b` |
| `frame3d_rotation` | start, end and up direction (3 values each) | the 3 by 3 direction table |
| `frame3d_local_stiffness` | `e`, `g`, `area`, `iy`, `iz`, `j`, `l` | the 12 by 12 stiffness table along the member |
| `frame3d_global_stiffness` | `e`, `g`, `area`, `iy`, `iz`, `j`, start, end, up | the 12 by 12 stiffness table in global axes |
| `frame3d_amplify_p_delta_af` | a first result, a force `p`, a critical force `p_cr` | the result made larger for the sway effect |
| `frame3d_combine` | load case results, one factor for each case, `count`, `len` | the sum of the cases times their factors |
| `inclined_rotation` | cosine and sine of the support angle | the 3 by 3 turn table |
| `inclined_restrain` | stiffness table, load list, size, node, cosine, sine | the table and list, changed for a sloped support |
| `inclined_restore` | movement list, size, node, cosine, sine | the movements back in global axes |
| `half_bandwidth` | a table, its length, `n` | how far from the diagonal the table has values |
| `band_from_dense` | a table, `n`, the half width `bw` | the narrow band form of the table |
| `band_ldlt_solve` | a band table, `bw`, a list `b`, `n` | the solution, in `b` |
| `frame_local_geometric_stiffness` | axial force `n`, `l` | the 6 by 6 table of the axial force effect, along the member |
| `frame_global_geometric_stiffness` | `n`, start, end | the same table in global axes |
| `timoshenko_local_stiffness` | `e`, `g`, `a`, shear area, `i`, `l` | 6 by 6 stiffness with shear movement, along the member |
| `timoshenko_global_stiffness` | `e`, `g`, `a`, shear area, `i`, start, end | the same table in global axes |
| `spring_local_stiffness` | `e`, `a`, `i`, `l`, end spring stiffnesses `k1`, `k2` | 6 by 6 stiffness with springs at the ends |
| `spring_fixed_end` | `e`, `i`, `l`, `k1`, `k2`, 6 end forces | 6 end forces with springs at the ends |
| `check_slices` | degrees of freedom `n`, lengths of work, movement and reaction lists | the status says if the lengths are right |
| `truss_check` | a truss model | the status says if the model is right |
| `frame_check` | a frame model | the status says if the model is right |
| `frame_solve_with_axial` | a frame, one axial force for each member, work list | movements and reactions, with the axial force effect |
| `frame_solve_prescribed` | a frame, known movements of the supports, work list | movements and reactions |
| `truss_solve_imposed` | a truss, strain of each bar, known movements, work list | movements and reactions |
| `bar_forces_imposed` | a truss, strain of each bar, movements | the force in each bar |
| `frame_solve_p_delta` | a frame, most passes, tolerance, work lists | movements, reactions, axial forces and the count of passes |

## Numbers with an uncertainty

Plain calls do not change. This section is for a program that has a standard deviation for an input.

Plain call, as above: `CALL "rm_frame_fef_uniform" USING BY VALUE LOAD-W SPAN-L BY REFERENCE END-FORCES DETAIL-AREA RETURNING RC`.

Uncertain call: copy `RMUNCERT` and call the C function that ends in `_propagate`, because COBOL passes arrays by reference. Give one value and one standard deviation for each input, in the order of the plain function. `BY VALUE NULL` means independent inputs. The example is `cobol/examples/beam_u.cob`.

How to read the note: after the call, `FEF-NOTE-U(K)` is 0 for output K, or kind + 256 * (input position + 1). Kind 1 is near_limit: the result is valid and the call gives status 0. Kind 2 is unavailable: value and standard deviation are NaN. `CALL "rm_frame_note_text" USING BY VALUE NOTE RETURNING PTR` gives the text. A negative, infinite or NaN standard deviation is an error with status 7.

## Release notes
- First release of the COBOL page: copybooks, tests and one example.

## Source
[The COBOL source folder](https://github.com/ricemath/ricemath-frame/tree/main/cobol)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.
Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
