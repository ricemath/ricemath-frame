# ricemath-frame

**Languages:** [Rust](https://github.com/ricemath/ricemath-frame/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-frame/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-frame/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-frame/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-frame/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-frame/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-frame/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-frame/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-frame/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-frame/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-frame/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-frame/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-frame/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-frame/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-frame/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-frame/blob/main/vb/README.md)

## In plain words
This library works out how a structure of beams or bars bends under its loads.
It tells you how far each joint moves, what force each support gives, and what forces act inside each member.

**What you can do with it:**
- Check a model before you solve it: [Truss::check](#trusscheck) and [Frame::check](#framecheck).
- Find the [stiffness](https://en.wikipedia.org/wiki/Stiffness) of one beam or bar, at any angle, with or without a hinge: [frame_local_stiffness](#frame_local_stiffness), [frame_global_stiffness](#frame_global_stiffness), [truss_global_stiffness](#truss_global_stiffness) and [released_local_stiffness](#released_local_stiffness).
- Turn a load on a member into the forces at its two ends: [fef_uniform](#fef_uniform), [fef_partial_uniform](#fef_partial_uniform), [fef_point](#fef_point), [fef_couple](#fef_couple), [fef_linear](#fef_linear), [fef_thermal](#fef_thermal) and [released_fixed_end](#released_fixed_end).
- Change a load from global directions to the directions of a member: [local_load](#local_load) and [projected_load](#projected_load).
- Solve a whole truss and find the force in each bar: [truss_solve](#truss_solve) and [bar_forces](#bar_forces).
- Solve a whole frame and find the forces at the ends of each member: [frame_solve](#frame_solve) and [member_end_forces](#member_end_forces).
- Look inside a member: find the force, the moment and the sag at any place along it with [section_forces](#section_forces) and [section_deflection](#section_deflection).
- Do the end-force work for many members in one call: [fef_uniform_batch](#fef_uniform_batch), [fef_point_batch](#fef_point_batch) and [fef_couple_batch](#fef_couple_batch).

**Who uses it:**
- Structural engineers who check how much a floor beam or a steel frame bends under a load.
- Roof and bridge designers who need the pull or push in each bar of a [truss](https://en.wikipedia.org/wiki/Truss).
- Mechanical engineers who study a machine frame, a crane arm or a test rig.
- Students and teachers who want to compare a hand calculation of a statics course with a computer result.
- Programmers who build a structure tool and want a small library that allocates no memory and has the same results on every platform.

**Main topics:**
- [Structural analysis](https://en.wikipedia.org/wiki/Structural_analysis): finding the movements and forces of a structure under loads. This is the aim of the whole library.
- [Direct stiffness method](https://en.wikipedia.org/wiki/Direct_stiffness_method): the method of the solvers. They add the <abbr title="the table of numbers that says how much force one unit of movement needs">stiffness</abbr> of every member into one big table and solve it.
- [Euler–Bernoulli beam theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory): the beam model that the library uses. A slender beam bends and stretches, and its cross-section stays flat.
- [Truss](https://en.wikipedia.org/wiki/Truss): a structure of straight bars with pin joints. Each bar only pulls or pushes along its length.
- [Stiffness matrix](https://en.wikipedia.org/wiki/Stiffness_matrix): the table that links the movements of the ends of a member to the forces at its ends.
- [Fixed end moment](https://en.wikipedia.org/wiki/Fixed_end_moment): the forces that a load causes when both ends of a member are held. The `fef_` functions give them.
- [Static condensation](https://en.wikipedia.org/wiki/Guyan_reduction) (Guyan reduction): a way to remove one unknown from a table. The library uses it for a member with a [hinge](https://en.wikipedia.org/wiki/Hinge).
- [Bending moment](https://en.wikipedia.org/wiki/Bending_moment) and [shear force](https://en.wikipedia.org/wiki/Shear_force): the inner forces of a beam. You can read them at any place along a member.
- [Cholesky decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition): the solver of the linear equations. The library uses an LDLᵀ form of it.

**Worked example.** A steel beam sticks out of a wall like a diving board (a [cantilever](https://en.wikipedia.org/wiki/Cantilever)). It is 4 m long and its bending stiffness `E·I` is 16000 kN·m². A person of 10 kN stands on its tip. These are test numbers from the doc test of [frame_solve](#frame_solve), in kN and m.
```rust
use ricemath_frame::{Frame, Member, NodalLoad, Release, Support, frame_solve};
let m = Member { start: 0, end: 1, e: 2.0e8_f64, area: 0.004, inertia: 8.0e-5,
    release: Release::Neither };
let frame = Frame {
    nodes: &[[0.0, 0.0], [4.0, 0.0]],
    members: &[m],
    supports: &[Support { node: 0, fix: [true; 3], spring: [0.0; 3] }],
    loads: &[NodalLoad { node: 1, force: [0.0, -10.0, 0.0] }],
    member_loads: &[],
};
let (mut work, mut disp, mut react) = ([0.0; 42], [0.0; 6], [0.0; 6]);
frame_solve(&frame, &mut work, &mut disp, &mut react).unwrap();
```
The tip moves down by `disp[4]`, which is `-P·l³/(3·E·I) = -640/48000 = -0.0133 m`. The wall gives a force `react[1] = 10` kN up and a moment `react[2] = 40` kN·m.

![A 4 m cantilever with a 10 kN load on its tip. The wall gives 10 kN up and a 40 kN m moment. The tip drops 0.0133 m, drawn far too large.](../images/cantilever-example.svg)

The library only calculates forces and movements. It does not say if a design is safe. A qualified person must check that.

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds one time. The form `name_u` takes measured numbers and gives the result with its standard deviation. The form `name_ratio` takes integers and exact ratios. It gives a `Fraction` only when the result is exact, which is when the function has a formula of `+ - * /` and whole powers, with no cases. Otherwise it gives the `f64` result of the plain function. A 64-bit integer that `f64` cannot hold (above 2^53) is an error, `Error::InvalidInput`. The file `docs/number-forms.tsv` has the list of the forms of each function.

For example, `fef_uniform(-3.0, 4.0)` gives `[0.0, 6.0, 4.0, 0.0, 6.0, -4.0]`, and `fef_uniform_ratio(-3_i32, 4_i32)` gives `Ok([0.0, 6.0, 4.0, 0.0, 6.0, -4.0])`, the same bits. Where the list says `native`, the function takes `f32` through its generic type: `fef_uniform(-3.0_f32, 4.0_f32)` gives the same six values in `f32`. The form `fef_uniform_u(Measured::new(-10.0_f64, 0.5).unwrap(), Measured::exact(4.0_f64))` gives a start shear of 20.0 with a standard deviation of 1.0.

## Words to know
- **[Frame](https://en.wikipedia.org/wiki/Structural_frame):** a structure of beams that are stiff. A stiff beam can bend, and it passes bending forces from one joint to the next.
- **[Truss](https://en.wikipedia.org/wiki/Truss):** a structure of straight bars with pin joints. A bar in a truss only pulls or pushes along its own length.
- **Node:** a joint. A node has a position `[x, y]`.
- **[Member](https://en.wikipedia.org/wiki/Beam_%28structure%29)** (beam): one beam of a frame, from a start node to an end node. A bar is the same idea for a truss.
- **[Support](https://en.wikipedia.org/wiki/Structural_support):** a node that is held in place, fully or partly. A support can also be a spring.
- **Reaction:** the force or moment that a support gives to hold the structure.
- **[Displacement](https://en.wikipedia.org/wiki/Displacement_%28geometry%29):** how far a node moves, and how much it turns. A turn is a rotation, in [radians](https://en.wikipedia.org/wiki/Radian).
- **[Degree of freedom](https://en.wikipedia.org/wiki/Degrees_of_freedom_%28mechanics%29):** one way a node can move. A truss node has 2 (right and up). A frame node has 3 (right, up and turn).
- **[Stiffness](https://en.wikipedia.org/wiki/Stiffness):** the force that you need for one unit of movement. A stiff part moves little under a load.
- **[Stiffness matrix](https://en.wikipedia.org/wiki/Stiffness_matrix):** a table of numbers that gives the stiffness of a member for each degree of freedom.
- **[Modulus of elasticity](https://en.wikipedia.org/wiki/Young%27s_modulus)** (`e`, also Young's modulus): how stiff the material is. It is force for each area.
- **[Second moment of area](https://en.wikipedia.org/wiki/Second_moment_of_area)** (`i`, also inertia): a number for the shape of the cross-section. A tall section has a large one and resists bending well. Its unit is length to the 4th power.
- **Local axes:** a coordinate system that follows the member. Local x points from the start node to the end node.
- **Global axes:** one fixed [coordinate system](https://en.wikipedia.org/wiki/Cartesian_coordinate_system) for the whole structure. X goes right and Y goes up.
- **[Direction cosines](https://en.wikipedia.org/wiki/Direction_cosine)** (`c` and `s`): the cosine and the sine of the angle of a member. The library uses them to turn local axes into global axes.
- **[Moment](https://en.wikipedia.org/wiki/Bending_moment):** a turning force. A moment that turns counterclockwise is positive.
- **[Shear force](https://en.wikipedia.org/wiki/Shear_force):** a force across the member. It tries to cut the member.
- **Axial force:** a force along the member. It pulls ([tension](https://en.wikipedia.org/wiki/Tension_%28physics%29)) or pushes ([compression](https://en.wikipedia.org/wiki/Compression_%28physics%29)).
- **[Fixed-end forces](https://en.wikipedia.org/wiki/Fixed_end_moment):** the forces that a load causes when both ends of a member are held fully. The solvers use them to include a load.
- **Release ([hinge](https://en.wikipedia.org/wiki/Hinge)):** a member end that cannot carry a moment. The end can turn freely.
- **[Static condensation](https://en.wikipedia.org/wiki/Guyan_reduction):** a way to remove the turn of a hinged end from the stiffness table, so that the end carries no moment.
- **[Distributed load](https://en.wikipedia.org/wiki/Structural_load):** a load that spreads over a length, in force for each length.
- **Mechanism:** a structure that is not held enough. It can move without bending, so it has no answer.
- **[Thermal expansion](https://en.wikipedia.org/wiki/Thermal_expansion):** a warm part grows. If its ends are held, the growth makes a force.
- **[LDLᵀ factorisation](https://en.wikipedia.org/wiki/Cholesky_decomposition):** a way to split a table into simple parts so that you can solve the equations `K u = P`. The solvers use it.

![Global axes X (right) and Y (up), the local axes of a tilted member from its start node to its end node, and the three degrees of freedom of a frame node: move in X, move in Y, and turn.](../images/frame-axes.svg)

## How the parts fit together
- **Describe the model.** A [Truss](#trusscheck) or a [Frame](#framecheck) holds the nodes, the bars or members, the supports and the loads on nodes. [Truss::dofs](#trussdofs), [Frame::dofs](#framedofs) and [work_len](#work_len) give the sizes of the lists that the solvers need.
- **Member stiffness.** The solvers build these tables for you. Call them yourself to study one member: [frame_local_stiffness](#frame_local_stiffness), [frame_global_stiffness](#frame_global_stiffness) and [truss_global_stiffness](#truss_global_stiffness). Use [released_local_stiffness](#released_local_stiffness) instead of the first one when an end has a hinge.
- **Loads on one member.** Each `fef_` function turns one kind of load into six end forces. Put the result in a member load of the frame. Call [released_fixed_end](#released_fixed_end) after it for a member with a hinge.
- **Loads in other directions.** Call [local_load](#local_load) or [projected_load](#projected_load) first when a load is given in global directions or for each horizontal length. Then give the numbers to [fef_uniform](#fef_uniform) (across) or [fef_axial_uniform](#fef_axial_uniform) (along).
- **Solve.** Use [truss_solve](#truss_solve) for pinned bars and [frame_solve](#frame_solve) for beams. Each gives the movements and the support reactions.
- **Read the results.** After [truss_solve](#truss_solve), call [bar_forces](#bar_forces). After [frame_solve](#frame_solve), call [member_end_forces](#member_end_forces), and then [section_forces](#section_forces) and [section_deflection](#section_deflection) for a place inside a member.
- **Many members.** The three `_batch` functions do the same work as [fef_uniform](#fef_uniform), [fef_point](#fef_point) and [fef_couple](#fef_couple) for lists of members.

![The usual order of calls: describe and check the model, make member loads, solve, then read the results.](../images/call-map.svg)

## Setting up a model
### work_len
**In plain words:** Tells you how much work space the solvers need. You give the number of degrees of freedom, and you get the size of the work list to prepare.

**More detail:** The solvers keep a stiffness matrix and a load list in your `work` list. The matrix has at most `n × n` numbers and the load list has at most `n` numbers, so `n * (n + 1)` always fits both. The solver uses less when some degrees of freedom are fixed by supports. The type is `usize`, so a very large `n` can overflow.

**How it fits:** Call it after [Truss::dofs](#trussdofs) or [Frame::dofs](#framedofs) and before [truss_solve](#truss_solve) or [frame_solve](#frame_solve).

- **Inputs:** `n`, the count of degrees of freedom (a whole number, from `Truss::dofs` or `Frame::dofs`). `n * (n + 1)` must fit in the whole-number type.
- **Result:** the number `n * (n + 1)`.
- **It fails when:** it does not return an error. A very large `n` makes the number too big for the type.
- **Method:** It multiplies `n` by `n + 1`.
- **Sources:** none named; method in docs/methods/model.md#work_len; record complete.
### Truss::dofs
**In plain words:** Tells you how many ways the nodes of a truss can move. You need this number to size the lists for `truss_solve`.

**More detail:** A [degree of freedom](https://en.wikipedia.org/wiki/Degrees_of_freedom_%28mechanics%29) is one independent way a node can move. A truss node can move right and up, so each node has 2. The number for node `k` and component `j` is `2 * k + j`, so the displacement list holds `[x, y]` for node 0, then node 1, and so on.

**How it fits:** Use the result to size `disp` and `react` for [truss_solve](#truss_solve), and give it to [work_len](#work_len) to size `work`.

- **Inputs:** the truss (no other input).
- **Result:** a whole number: 2 for each node.
- **It fails when:** it does not fail.
- **Method:** It multiplies the node count by 2.
- **Sources:** none named; method in docs/methods/model.md#trussdofs; record complete.
### Frame::dofs
**In plain words:** Tells you how many ways the nodes of a frame can move. You need this number to size the lists for `frame_solve`.

**More detail:** A [degree of freedom](https://en.wikipedia.org/wiki/Degrees_of_freedom_%28mechanics%29) is one independent way a node can move. A frame node can move right, move up and turn, so each node has 3. The number for node `k` and component `j` is `3 * k + j`, so the lists hold `[x, y, turn]` for node 0, then node 1, and so on.

**How it fits:** Use the result to size `disp` and `react` for [frame_solve](#frame_solve), and give it to [work_len](#work_len) to size `work`.

- **Inputs:** the frame (no other input).
- **Result:** a whole number: 3 for each node.
- **It fails when:** it does not fail.
- **Method:** It multiplies the node count by 3.
- **Sources:** none named; method in docs/methods/model.md#framedofs; record complete.
### Truss::check
**In plain words:** Checks that a truss description is complete and makes sense. Use it before you trust the data of a model.

**More detail:** The check only looks at the input. It does not solve anything, and it does not say if the truss is stable. It tests the nodes first, then each bar, then the supports, then the loads, and it reports the first fault. A truss has no bending, so a support must not hold a rotation and a load must not be a moment.

**How it fits:** [truss_solve](#truss_solve) and [bar_forces](#bar_forces) call this check themselves, so call it on its own only to find a fault early. The matching check for beams is [Frame::check](#framecheck).

- **Inputs:** the truss: node coordinates, bars (start and end node, modulus of elasticity `e`, area), supports and nodal loads. Node numbers must exist. All numbers must be finite. `e` and area must be more than 0. A spring must not be negative.
- **Result:** nothing when the model is valid.
- **It fails when:** a number is not finite, a node number does not exist, a bar has no valid length or property, a support has a rotation, or a load has a moment.
- **Method:** It tests each part of the model in a fixed order and stops at the first fault.
- **Sources:** none named; method in docs/methods/model.md#trusscheck; record complete.
### Frame::check
**In plain words:** Checks that a frame description is complete and makes sense. Use it before you trust the data of a model.

**More detail:** The check only looks at the input. It does not solve anything, and it does not say if the frame is stable. It tests the nodes first, then each member, then the supports, then the nodal loads, then the member loads, and it reports the first fault. A support component can be fixed or sprung, but not both.

**How it fits:** [frame_solve](#frame_solve) and [member_end_forces](#member_end_forces) call this check themselves. The matching check for pinned bars is [Truss::check](#trusscheck).

- **Inputs:** the frame: node coordinates, members (start and end node, `e`, area, inertia, release), supports, nodal loads and member loads. Node and member numbers must exist. All numbers must be finite. `e`, area and inertia must be more than 0. A support component must not be both fixed and on a spring.
- **Result:** nothing when the model is valid.
- **It fails when:** a number is not finite, a node or member number does not exist, a member has no valid length or property, or a support is both fixed and on a spring.
- **Method:** It tests each part of the model in a fixed order and stops at the first fault.
- **Sources:** none named; method in docs/methods/model.md#framecheck; record complete.

## Member stiffness
### frame_local_stiffness
**In plain words:** Tells you how stiff one beam is, in the axes of the beam. Use it when you want the stiffness of a single beam of known length and material.

**More detail:** The [stiffness matrix](https://en.wikipedia.org/wiki/Stiffness_matrix) links the six end movements of a beam to the six end forces. This one follows the [Euler–Bernoulli beam](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) model: the beam bends and stretches, and a flat cross-section stays flat and square to the beam. Write `p = EA/l`, `q = 12EI/l³`, `g = 6EI/l²`, `h = 4EI/l` and `h2 = 2EI/l`. Then the axial terms are `±p`, the shear terms are `±q`, and the turn terms are `g`, `h` and `h2`. For `E = 2e8`, `A = 0.004`, `I = 8e-5` and `l = 4` (test numbers, kN and m), `EA/l = 200000` and `12EI/l³ = 3000`.

**How it fits:** Use [frame_global_stiffness](#frame_global_stiffness) when the beam is not along the X axis, and [released_local_stiffness](#released_local_stiffness) when an end has a hinge. [frame_solve](#frame_solve) builds these tables for you.

- **Inputs:** `e` is the modulus of elasticity (force per area, more than 0). `a` is the cross-section area (more than 0). `i` is the second moment of area of the cross-section (length to the 4th power, more than 0). `l` is the length (more than 0). All values are finite and in consistent units.
- **Result:** a 6 by 6 table in the order `[u1, v1, turn1, u2, v2, turn2]`: along, across and turn at the start, then at the end.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite (error `NoValue`).
- **Method:** It builds the table of the Euler-Bernoulli beam from `EA/l` and the bending terms `12EI/l³`, `6EI/l²`, `4EI/l` and `2EI/l`.
- **Sources:** mcguire2000; method in docs/methods/element.md#frame_local_stiffness; record complete.
### frame_global_stiffness
**In plain words:** Tells you how stiff one beam is, when it lies at any angle in the structure. You give the two end points of the beam.

**More detail:** The local table of [frame_local_stiffness](#frame_local_stiffness) is turned to the global axes with `Tᵀ k T`. Here `T` is a [rotation matrix](https://en.wikipedia.org/wiki/Rotation_matrix) built from the [direction cosines](https://en.wikipedia.org/wiki/Direction_cosine) `c` and `s` of the beam, where `c` is the cosine and `s` is the sine of the angle of the beam. The length comes from the two end points. The result is the table that [frame_solve](#frame_solve) adds into the table of the whole structure.

**How it fits:** It is the global version of [frame_local_stiffness](#frame_local_stiffness). For a truss bar use [truss_global_stiffness](#truss_global_stiffness).

- **Inputs:** `e`, `a` and `i` as in `frame_local_stiffness` (more than 0). `start` and `end` are the end points `[x, y]` in length units. Both are finite and they are not the same point.
- **Result:** a 6 by 6 table in global axes, in the order `[x1, y1, turn1, x2, y2, turn2]`.
- **It fails when:** `e`, `a` or `i` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It builds the local table and turns it into global axes with the angle of the beam.
- **Sources:** mcguire2000; method in docs/methods/element.md#frame_global_stiffness; record complete.
### truss_global_stiffness
**In plain words:** Tells you how stiff one truss bar is, when it lies at any angle. A truss bar only pulls or pushes along its length.

**More detail:** A bar in a [truss](https://en.wikipedia.org/wiki/Truss) only pulls or pushes, so its stiffness is `p = EA/l` along its own axis. The table has the entries `p·c·c`, `p·c·s` and `p·s·s`, with signs, where `c` and `s` are the [direction cosines](https://en.wikipedia.org/wiki/Direction_cosine) of the bar. The four movements are `[x1, y1, x2, y2]`. A bar has no bending term and no turn.

**How it fits:** [truss_solve](#truss_solve) builds this table for each bar. For a beam that bends, use [frame_global_stiffness](#frame_global_stiffness).

- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `start` and `end` are the end points `[x, y]`, finite and different.
- **Result:** a 4 by 4 table in the order `[x1, y1, x2, y2]`.
- **It fails when:** `e` or `a` is not finite or not more than 0, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It multiplies the axial stiffness `EA/l` by the products of the direction cosines of the bar.
- **Sources:** mcguire2000; method in docs/methods/element.md#truss_global_stiffness; record complete.
### released_local_stiffness
**In plain words:** Tells you how stiff a beam is when one or both ends have a hinge. Use it for a beam that is pinned to its neighbour.

**More detail:** A hinge cannot carry a moment. The function removes the turn of each hinged end from the full table with [static condensation](https://en.wikipedia.org/wiki/Guyan_reduction), so the row and the column of that turn become 0. The movements along and across the beam keep a stiffness, but the beam gives no moment at the hinge. `Neither` gives the same table as [frame_local_stiffness](#frame_local_stiffness).

**How it fits:** Use it instead of [frame_local_stiffness](#frame_local_stiffness) for a member with a hinge. Use [released_fixed_end](#released_fixed_end) for the loads of the same member; [frame_solve](#frame_solve) does both for you.

- **Inputs:** `e`, `a`, `i` and `l` as in `frame_local_stiffness`. `release` says which end is a hinge: `Neither`, `Start`, `End` or `Both`.
- **Result:** a 6 by 6 table in local axes. A hinged end carries no moment.
- **It fails when:** `e`, `a`, `i` or `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It removes the turn of the hinged end from the full table by static condensation.
- **Sources:** none named; method in docs/methods/release.md#released_local_stiffness; record complete.

## Loads on one member
Each function in this group gives six fixed-end forces in local axes. The order is `[axial1, shear1, moment1, axial2, shear2, moment2]`. A transverse load acts along local y. A negative value is down on a horizontal member.

![An even load w on a member of length l that is held at both ends. Each end gives a shear force w·l/2 and a moment w·l²/12.](../images/fixed-end-forces.svg)

### fef_uniform
**In plain words:** Tells you the end forces of a beam that carries an even load along its whole length. Use it for the weight of a floor on a beam.

**More detail:** Imagine both ends of the beam held fully, so they cannot move or turn. The load then pushes on the holds. The holds give a shear force `w·l/2` at each end and moments `w·l²/12`, with opposite turn directions at the two ends. This is the classic [fixed-end moment](https://en.wikipedia.org/wiki/Fixed_end_moment) result for an even load. The result holds the forces that the held ends apply to the member. For `w = -10` and `l = 4`, the shear is `20` and the start moment is `40/3`.

**How it fits:** Use [fef_partial_uniform](#fef_partial_uniform) when the load covers only a part, and [fef_linear](#fef_linear) when it grows or falls along the member. Put the result in a member load of [frame_solve](#frame_solve), and call [released_fixed_end](#released_fixed_end) first for a member with a hinge. [fef_uniform_batch](#fef_uniform_batch) does many members at once.

- **Inputs:** `w` is the load for each length (finite, force per length). `l` is the member length (more than 0).
- **Result:** six end forces. The shear is `-w·l/2` at each end. The moments are `-w·l²/12` at the start and `w·l²/12` at the end.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It uses the closed formula for a beam with both ends held.
- **Sources:** none named; method in docs/methods/fixed_end.md#fef_uniform; record complete.
### fef_partial_uniform
**In plain words:** Tells you the end forces of a beam when an even load covers only a part of it. Use it for a stack of goods on a part of a beam.

**More detail:** The load covers the length from `a` to `b`. The function adds up the effect of the load along that length, weighted by the [shape functions](https://en.wikipedia.org/wiki/Hermite_interpolation) of the beam, which say how much of a load at each place goes to each end. It does this with a three-point [Gauss–Legendre rule](https://en.wikipedia.org/wiki/Gaussian_quadrature). The rule is exact here, because the weighted load is a polynomial of degree 3 or less (in exact arithmetic). Both `a` and `b` are distances from the start node.

**How it fits:** It is the general form of [fef_uniform](#fef_uniform); for `a = 0` and `b = l` the two agree. For a load that changes along the member use [fef_linear](#fef_linear).

- **Inputs:** `w` is the load for each length (finite). `a` is the start of the load, measured from the start node (from 0 to `l`). `b` is the end of the load, measured from the start node (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, `b` is not more than `a` or is more than `l`, or a result is not finite.
- **Method:** It integrates the load against the beam shape functions with an exact three-point Gauss-Legendre rule.
- **Sources:** none named; method in docs/methods/fixed_end.md#fef_partial_uniform; record complete.
### fef_point
**In plain words:** Tells you the end forces of a beam that carries one force at one place. Use it for a machine that stands on a beam.

**More detail:** One force `p` acts at distance `a` from the start. The end forces are `-p` times the shape functions of the beam at that place. The same [shape functions](https://en.wikipedia.org/wiki/Hermite_interpolation) say how much of the force each end takes. For `p = -8`, `a = 2` and `l = 4` (a force at the middle), the result is `[0, 4, 4, 0, 4, -4]`: each end takes half the force.

**How it fits:** Use [fef_couple](#fef_couple) for a moment at a place, [fef_axial_point](#fef_axial_point) for a force along the beam, and [fef_uniform](#fef_uniform) for a load that spreads. A force on a node is a nodal load of [frame_solve](#frame_solve), not a member load.

- **Inputs:** `p` is the force across the beam (finite, force). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It uses the beam shape functions at the place of the force.
- **Sources:** none named; method in docs/methods/fixed_end.md#fef_point; record complete.
### fef_couple
**In plain words:** Tells you the end forces of a beam that carries one turning force at one place. Use it for a bracket that pushes a moment into a beam.

**More detail:** A couple is a pure turning force at distance `a` from the start. The end forces are `-m` times the slopes of the beam shape functions at that place, because a moment works on the turn of the beam. For `m = 8`, `a = 2` and `l = 4`, the result is `[0, 3, 2, 0, -3, 2]`. A positive moment turns counterclockwise.

**How it fits:** Use [fef_point](#fef_point) for a force at a place. A moment that acts on a node, and not on the member, is a nodal load of [frame_solve](#frame_solve).

- **Inputs:** `m` is the moment (finite, force times length). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `m` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It uses the slopes of the beam shape functions at the place of the moment.
- **Sources:** none named; method in docs/methods/fixed_end.md#fef_couple; record complete.
### fef_uniform_batch
**In plain words:** Does the work of `fef_uniform` for many members in one call. Each result has the same bits as the single call.

**More detail:** A batch function takes lists and fills a list of results. Item `i` of the output has exactly the bits, or the error, of [fef_uniform](#fef_uniform) called with item `i` of each input list. The work runs in chunks of at most 64 items. One bad item gives an error in its own place and does not stop the other items. The function does not allocate memory.

**How it fits:** Use it when you have many members with an even load. For one member call [fef_uniform](#fef_uniform). The other batch functions are [fef_point_batch](#fef_point_batch) and [fef_couple_batch](#fef_couple_batch).

- **Inputs:** `w` and `l` are slices of the same length as the output slice.
- **Result:** one result for each member: six end forces or the error of `fef_uniform`.
- **It fails when:** a slice is not as long as the output slice. Nothing is written then.
- **Method:** It calls the same arithmetic as `fef_uniform` for each member, in the same order.
- **Sources:** same method as `fef_uniform`.
### fef_point_batch
**In plain words:** Does the work of `fef_point` for many members in one call. Each result has the same bits as the single call.

**More detail:** A batch function takes lists and fills a list of results. Item `i` of the output has exactly the bits, or the error, of [fef_point](#fef_point) called with item `i` of each input list. The work runs in chunks of at most 64 items. One bad item gives an error in its own place and does not stop the other items. The function does not allocate memory.

**How it fits:** For one member call [fef_point](#fef_point). The other batch functions are [fef_uniform_batch](#fef_uniform_batch) and [fef_couple_batch](#fef_couple_batch).

- **Inputs:** `p`, `a` and `l` are slices of the same length as the output slice.
- **Result:** one result for each member: six end forces or the error of `fef_point`.
- **It fails when:** a slice is not as long as the output slice. Nothing is written then.
- **Method:** It calls the same arithmetic as `fef_point` for each member, in the same order.
- **Sources:** same method as `fef_point`.
### fef_couple_batch
**In plain words:** Does the work of `fef_couple` for many members in one call. Each result has the same bits as the single call.

**More detail:** A batch function takes lists and fills a list of results. Item `i` of the output has exactly the bits, or the error, of [fef_couple](#fef_couple) called with item `i` of each input list. The work runs in chunks of at most 64 items. One bad item gives an error in its own place and does not stop the other items. The function does not allocate memory.

**How it fits:** For one member call [fef_couple](#fef_couple). The other batch functions are [fef_uniform_batch](#fef_uniform_batch) and [fef_point_batch](#fef_point_batch).

- **Inputs:** `m`, `a` and `l` are slices of the same length as the output slice.
- **Result:** one result for each member: six end forces or the error of `fef_couple`.
- **It fails when:** a slice is not as long as the output slice. Nothing is written then.
- **Method:** It calls the same arithmetic as `fef_couple` for each member, in the same order.
- **Sources:** same method as `fef_couple`.
### batch_kernel
**In plain words:** Tells you which kernel the batch functions use. It gives the text `scalar`, `avx2` or `neon`.

**More detail:** A kernel is the piece of code that does the arithmetic of the batch functions. The scalar kernel does one item after the other. When you build the library with the optional `simd` feature, the function can also give `neon` (on ARM64) or `avx2` (on supported x86-64 processors); these use [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) to work on several items at once. All kernels give the same bits.

**How it fits:** Call it to learn which kernel runs behind [fef_uniform_batch](#fef_uniform_batch), [fef_point_batch](#fef_point_batch) and [fef_couple_batch](#fef_couple_batch).

- **Result:** the text `scalar` when the `simd` feature is off or the processor does not support it; `avx2` (x86-64) or `neon` (ARM64) when the `simd` feature is on and the processor supports it.
- **Method:** The function checks at run time whether the `simd` kernel can run. If it can, it names that kernel; if not, it names `scalar`.
- **Sources:** none named; method in docs/methods/kernel.md#batch_kernel; record complete.
### fef_linear
**In plain words:** Tells you the end forces of a beam that carries a load that grows or falls in a straight line. Use it for the push of soil or water on a wall.

**More detail:** The load has the size `w1` at `a` and `w2` at `b`, and it changes in a straight line between them. A triangle (`w1 = 0`) and a trapezoid are both possible. The function adds up the effect of the load along `[a, b]` with the beam [shape functions](https://en.wikipedia.org/wiki/Hermite_interpolation), as [fef_partial_uniform](#fef_partial_uniform) does. Positive loads act along the local `y` axis.

**How it fits:** For a constant load on the same length use [fef_partial_uniform](#fef_partial_uniform). Pass the result as a member load to [frame_solve](#frame_solve).

- **Inputs:** `w1` is the load for each length at `a` (finite). `w2` is the load for each length at `b` (finite). `a` is the start of the load (from 0, less than `b`). `b` is the end of the load (more than `a`, up to `l`). `l` is the length (more than 0).
- **Result:** six end forces.
- **It fails when:** `w1` or `w2` is not finite, `l` is not finite or not more than 0, `a` is not finite or is negative, `b` is not more than `a` or is more than `l`, or a result is not finite.
- **Method:** It integrates the straight-line load against the beam shape functions.
- **Sources:** none named; method in docs/methods/varying.md#fef_linear; record complete.
### fef_axial_uniform
**In plain words:** Tells you the end forces of a beam that carries an even load along its own axis. Use it for friction along a pipe.

**More detail:** An axial load pulls or pushes along the beam. A beam that is held at both ends shares the total load `n·l` equally: each end takes half. The result has no shear or moment, only the two axial values `-n·l/2`.

**How it fits:** For one axial force at one place use [fef_axial_point](#fef_axial_point). For a load across the beam use [fef_uniform](#fef_uniform). A heat load along the beam is [fef_thermal](#fef_thermal).

- **Inputs:** `n` is the load for each length along the member (finite). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero. Each is half of the total load, with a minus sign.
- **It fails when:** `n` is not finite, `l` is not finite or not more than 0, or a result is not finite.
- **Method:** It shares the total load `n·l` equally between the two ends.
- **Sources:** none named; method in docs/methods/varying.md#fef_axial_uniform; record complete.
### fef_axial_point
**In plain words:** Tells you the end forces of a beam that carries one push or pull along its axis at one place.

**More detail:** A force `p` along the axis at distance `a` from the start is shared by the two held ends. The start takes `-p·(l − a)/l` and the end takes `-p·a/l`. The end that is nearer to the force takes the larger share. A force at an end goes fully into that end.

**How it fits:** For a spread axial load use [fef_axial_uniform](#fef_axial_uniform). For a force across the beam use [fef_point](#fef_point).

- **Inputs:** `p` is the axial force (finite). `a` is the place, measured from the start node (from 0 to `l`). `l` is the length (more than 0).
- **Result:** six end forces. Only the two axial values are not zero.
- **It fails when:** `p` is not finite, `l` is not finite or not more than 0, `a` is outside 0 to `l`, or a result is not finite.
- **Method:** It shares the force between the two ends in the ratio of the distances.
- **Sources:** none named; method in docs/methods/varying.md#fef_axial_point; record complete.
### fef_thermal
**In plain words:** Tells you the end forces that heat puts into a beam that cannot grow or bend. Use it when a beam is warmer than the air, or when its top is warmer than its bottom.

**More detail:** A warm bar wants to grow by [thermal expansion](https://en.wikipedia.org/wiki/Thermal_expansion), but the held ends stop it, so the ends feel a force. The axial force is `N = E·A·(α·dt)`. A top side that is warmer than the bottom wants to bend the beam, and the ends hold it straight, with the moment `M = E·I·(α·dt_grad/depth)`. The result is `[N, 0, -M, -N, 0, M]`. The sign of `dt_grad` is top minus bottom, and top is the side of the local `y` axis.

**How it fits:** Use the result as a member load of [frame_solve](#frame_solve). For a mechanical axial load use [fef_axial_uniform](#fef_axial_uniform) instead. Use [released_fixed_end](#released_fixed_end) for a member with a hinge.

- **Inputs:** `e` is the modulus of elasticity (more than 0). `a` is the area (more than 0). `i` is the second moment of area (more than 0). `alpha` is the expansion for each degree of temperature (finite). `dt` is the change of temperature of the whole member (finite). `dt_grad` is the top temperature minus the bottom temperature (finite). `depth` is the height of the cross-section (more than 0).
- **Result:** six end forces in local axes: an axial pair and a moment pair.
- **It fails when:** `e`, `a`, `i` or `depth` is not finite or not more than 0, `alpha`, `dt` or `dt_grad` is not finite, or a result is not finite.
- **Method:** It multiplies the strain from the heat by the axial and bending stiffness.
- **Sources:** none named; method in docs/methods/thermal.md#fef_thermal; record complete.
### released_fixed_end
**In plain words:** Changes the end forces of a load when a member has a hinge. Use it after one of the `fef_` functions, for a member with a hinge.

**More detail:** A load puts a moment into each end of a member that is held fully. If an end has a hinge, that end cannot keep the moment, so the moment goes away and the other forces change to keep the member in balance. The function does this by [static condensation](https://en.wikipedia.org/wiki/Guyan_reduction). The moment of each hinged end in the result is 0.

**How it fits:** Call it once on the result of a `fef_` function such as [fef_uniform](#fef_uniform). The matching stiffness is [released_local_stiffness](#released_local_stiffness). Do not apply it twice.

- **Inputs:** `l` is the member length (more than 0). `fef` is the six end forces from a `fef_` function (all finite). `release` is `Neither`, `Start`, `End` or `Both`.
- **Result:** six end forces for the member with the hinge.
- **It fails when:** `l` is not finite or not more than 0, a value of `fef` is not finite, or a result is not finite.
- **Method:** It removes the moment of each hinged end by static condensation.
- **Sources:** none named; method in docs/methods/release.md#released_fixed_end; record complete.

## Loads in other directions
### local_load
**In plain words:** Turns a load that you know in global directions into the directions along and across a member. Use it before the `fef_` functions, when a load does not follow the member.

**More detail:** A load in the global X and Y directions is turned to the local axes of the member, where local `x` points from start to end. The function uses the [direction cosines](https://en.wikipedia.org/wiki/Direction_cosine) `c` and `s` of the member. The result `[along, across]` is `[c·qx + s·qy, c·qy − s·qx]`. The load stays a load for each length of the member.

**How it fits:** Call it before the `fef_` functions: give the second number (across) to [fef_uniform](#fef_uniform) and the first number (along) to [fef_axial_uniform](#fef_axial_uniform). For a vertical load that is given for each horizontal length use [projected_load](#projected_load).

- **Inputs:** `qx` and `qy` are the load components for each member length in global X and Y (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each length in local axes.
- **It fails when:** `qx` or `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It rotates the load by the angle of the member.
- **Sources:** none named; method in docs/methods/projection.md#local_load; record complete.
### projected_load
**In plain words:** Turns a vertical load that is given for each horizontal length into a load for each member length. Use it for snow on a sloping roof rafter.

**More detail:** Snow and some other loads are given for each metre of horizontal length. A sloping member is longer than its horizontal part, so its own load for each length is smaller. The function scales the load by `|c|`, the cosine of the angle of the member, and splits it into `[s·w, c·w]` in the local axes. A vertical member gets 0.

**How it fits:** Use it instead of [local_load](#local_load) when the load is for each horizontal length. Give the second number (across) to [fef_uniform](#fef_uniform) and the first (along) to [fef_axial_uniform](#fef_axial_uniform).

- **Inputs:** `qy` is the vertical load for each horizontal length (finite). `start` and `end` are the member end points `[x, y]` (finite and different).
- **Result:** two numbers `[along, across]`, the load for each member length in local axes.
- **It fails when:** `qy` is not finite, a point is not finite, the two points are the same, or a result is not finite.
- **Method:** It scales the vertical load to a load for each member length, then splits it into the local axes.
- **Sources:** none named; method in docs/methods/projection.md#projected_load; record complete.

## Solving a model
### truss_solve
**In plain words:** Tells you how a whole truss moves under its loads, and what force each support gives. Use it when all members are pinned bars.

**More detail:** The function builds the [stiffness matrix](https://en.wikipedia.org/wiki/Stiffness_matrix) `K` of the whole truss from its bars, adds the supports (fixed or on springs), and solves `K u = P` for the movements `u` under the loads `P`. This is the [direct stiffness method](https://en.wikipedia.org/wiki/Direct_stiffness_method). The solver is an LDLᵀ factorisation (a form of [Cholesky decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition)). If a pivot is too small, the truss can move without stretching a bar. It is then a mechanism and the error is `Unstable`. The reactions are then found from the movements. `f64` is the safer choice for bars with very different sizes.

**How it fits:** Check the model with [Truss::check](#trusscheck) and size the lists with [Truss::dofs](#trussdofs) and [work_len](#work_len). Then call [bar_forces](#bar_forces) with the `disp` result. For beams that bend use [frame_solve](#frame_solve).

- **Inputs:** `truss` is the model (see `Truss::check`). `work` is a list of at least `work_len(n)` numbers, where `n` is `Truss::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y]` for each node. Use consistent units.
- **Result:** `disp` holds the movement of each node. `react` holds the support force at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the truss is a mechanism (error `Unstable`, with the degree of freedom that failed), or a result is not finite.
- **Method:** It builds the stiffness matrix of the whole truss, solves `K u = P` with an LDLT factorization, then finds the reactions.
- **Sources:** none named; method in docs/methods/truss.md#truss_solve; record complete.
### bar_forces
**In plain words:** Tells you the pull or push in each bar of a truss after you solved it. Use it when you want to know which bars are in tension.

**More detail:** Each bar has a start and an end. The function takes the movements of the two ends from `disp`, finds how much the bar got longer, and multiplies by its stiffness `E·A/l`. In formula: `N = E·(A/l)·(c·du + s·dv)`, where `du` and `dv` are the change of the end movements in X and Y. A positive value means tension; a negative value means compression.

**How it fits:** Call it after [truss_solve](#truss_solve), with the same truss and its `disp`. For frames use [member_end_forces](#member_end_forces).

- **Inputs:** `truss` is the model. `disp` is the result of `truss_solve` (exactly `Truss::dofs` numbers). `out` is a list that the function fills, one number for each bar.
- **Result:** `out` holds the axial force of each bar. A pull is positive.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite. It does not check that the truss is stable.
- **Method:** It multiplies the stiffness of each bar by the change of its length.
- **Sources:** none named; method in docs/methods/truss.md#bar_forces; record complete.
### frame_solve
**In plain words:** Tells you how a whole frame moves under its loads, and what force and moment each support gives. Use it for any frame of beams, with or without hinges.

**More detail:** The function builds the [stiffness matrix](https://en.wikipedia.org/wiki/Stiffness_matrix) `K` of the whole frame from its members, with hinges by [static condensation](https://en.wikipedia.org/wiki/Guyan_reduction). It subtracts the fixed-end forces of the member loads, adds the nodal loads and the supports, and solves `K u = P` (the [direct stiffness method](https://en.wikipedia.org/wiki/Direct_stiffness_method)). The solver is an LDLᵀ factorisation. A frame with too few supports, or a node whose members are all hinged, is a mechanism and gives `Unstable`. In the doc test, a cantilever of `l = 4`, `EI = 16000` and a tip load of 10 down gives a tip drop of `P·l³/(3EI)`, and a wall reaction of 10 and a wall moment of 40.

**How it fits:** Check the model with [Frame::check](#framecheck), size the lists with [Frame::dofs](#framedofs) and [work_len](#work_len), and make member loads with the `fef_` functions. After the solve call [member_end_forces](#member_end_forces). For pinned bars only, use [truss_solve](#truss_solve).

- **Inputs:** `frame` is the model (see `Frame::check`). Member loads hold the end forces from the `fef_` functions. `work` is a list of at least `work_len(n)` numbers, where `n` is `Frame::dofs`. `disp` and `react` are lists of exactly `n` numbers that the function fills. The order is `[x, y, turn]` for each node.
- **Result:** `disp` holds the movement and turn of each node. `react` holds the support force or moment at each degree of freedom.
- **It fails when:** the model is not valid, a list has the wrong length, the frame is a mechanism (error `Unstable`), or a result is not finite.
- **Method:** It builds the stiffness matrix of the whole frame, solves `K u = P` with an LDLT factorization, then finds the reactions.
- **Sources:** mcguire2000; method in docs/methods/frame.md#frame_solve; record complete.
### member_end_forces
**In plain words:** Tells you the forces at both ends of each member after you solved a frame. Use it to see what each beam carries.

**More detail:** For each member, the function takes the movements of its two ends from `disp`, turns them to local axes, multiplies by the member stiffness, and adds the fixed-end forces of its loads. In formula: `q = k·T·u + fef`. The values are forces that act on the member, so a positive `N1` is compression at the start end. The numbers are `[N1, V1, M1, N2, V2, M2]`: axial force, shear force and bending moment at both ends.

**How it fits:** Call it after [frame_solve](#frame_solve), with the same frame. Then use the six numbers as `q` in [section_forces](#section_forces) to look inside the member. For a truss use [bar_forces](#bar_forces).

- **Inputs:** `frame` is the model. `disp` is the result of `frame_solve` (exactly `Frame::dofs` numbers). `out` is a list of 6-number rows that the function fills, one row for each member.
- **Result:** each row holds `[N1, V1, M1, N2, V2, M2]` in local axes: axial force, shear force and moment at the start and at the end.
- **It fails when:** the model is not valid, `disp` or `out` has the wrong length, or a result is not finite.
- **Method:** It multiplies the stiffness of each member by its end movements and adds the fixed-end forces of its loads.

## Results along a member
### section_forces
**In plain words:** Tells you the axial force, shear force and moment at one place along a member. Use it to find the place where the moment is largest.

**More detail:** The function starts from the forces at the start end and follows the member to the place `x`. It adds the push of the even loads on the way. In formula: `[N, V, M] = [-(N1 + n·x), V1 + w·x, x·(V1 + w·x/2) − M1]`. A [bending moment](https://en.wikipedia.org/wiki/Bending_moment) and a [shear force](https://en.wikipedia.org/wiki/Shear_force) found at many places give the moment diagram and the shear diagram. The load `w` must be the same even load that you gave to the member.

**How it fits:** Take `q` from [member_end_forces](#member_end_forces). Use [section_deflection](#section_deflection) for how far the member bends at the same place.

- **Inputs:** `q` is the six end forces of the member from `member_end_forces`. `w` is the even transverse load for each length on the member (finite). `n` is the even axial load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** three numbers `[N, V, M]` at `x`.
- **It fails when:** a value of `q`, `w` or `n` is not finite, `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.
- **Method:** It starts from the forces at the start end and adds the effect of the even loads up to `x`.
- **Sources:** none named; method in docs/methods/diagram.md#section_forces; record complete.
### section_deflection
**In plain words:** Tells you how far a member bends at one place along its length. Use it to check the sag of a beam.

**More detail:** The sideways movement at `x` starts from the end movements `d`. The function mixes them with the [Hermite shape functions](https://en.wikipedia.org/wiki/Hermite_interpolation) of the beam, and the shape is a cubic curve. An even load adds the extra sag `w·(x·(l − x))²/(24·E·I)`, because a loaded span sags more than the end movements say. The first number `u` is the movement along the member and `v` is the movement across it.

**How it fits:** The six end movements `d` are in the local axes of the member; take them from the `disp` of [frame_solve](#frame_solve) and turn them to those axes. Use [section_forces](#section_forces) for forces at the same place.

- **Inputs:** `d` is the six end movements of the member in local axes. `e` is the modulus of elasticity (more than 0). `i` is the second moment of area (more than 0). `w` is the even transverse load for each length (finite). `l` is the length (more than 0). `x` is the place, measured from the start node (from 0 to `l`).
- **Result:** two numbers `[u, v]`: the movement along the member and across it at `x`.
- **It fails when:** a value of `d` or `w` is not finite, `e`, `i` or `l` is not finite or not more than 0, `x` is outside 0 to `l`, or a result is not finite.
- **Method:** It mixes the end movements with the beam shape functions and adds the extra sag from the even load.
- **Sources:** none named; method in docs/methods/diagram.md#section_deflection; record complete.

## Numbers with an uncertainty

Each function below has a second form with the suffix `_u`. It takes one `Measured` number (a value and a standard deviation; the type is shared by the ricemath libraries) for each real input, in the order of the plain function, and gives the same value with a standard deviation. Use the `_propagate` form for arrays and a correlation matrix. The plain call does not change.

- `section_forces` takes plain numbers only. It has no uncertain form.
- `section_deflection` takes plain numbers only. It has no uncertain form.
- `section_forces_point` takes plain numbers only. It has no uncertain form.
- `section_forces_linear` takes plain numbers only. It has no uncertain form.
- `section_forces_couple` takes plain numbers only. It has no uncertain form.
- `section_deflection_point` takes plain numbers only. It has no uncertain form.
- `section_deflection_couple` takes plain numbers only. It has no uncertain form.
- `section_deflection_linear` takes plain numbers only. It has no uncertain form.
- `frame_local_stiffness_u(e, a, i, l)`: the result of [frame_local_stiffness](#frame_local_stiffness) with a standard deviation. Input limits: e, a, i and l finite and greater than 0. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `frame_global_stiffness` takes plain numbers only. It has no uncertain form.
- `truss_global_stiffness` takes plain numbers only. It has no uncertain form.
- `frame_local_geometric_stiffness_u(n, l)`: the result of `frame_local_geometric_stiffness` with a standard deviation. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `frame_global_geometric_stiffness` takes plain numbers only. It has no uncertain form.
- `fef_uniform_u(w, l)`: the result of [fef_uniform](#fef_uniform) with a standard deviation. Input limits: w finite; l finite and greater than zero. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `fef_partial_uniform_u(w, a, b, l)`: the result of [fef_partial_uniform](#fef_partial_uniform) with a standard deviation. Input limits: w finite; l finite and positive; a finite in [0, l]; b finite with a < b <= l. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `fef_point_u(p, a, l)`: the result of [fef_point](#fef_point) with a standard deviation. Input limits: p finite; l finite and positive; a finite in [0, l]. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `fef_couple_u(m, a, l)`: the result of [fef_couple](#fef_couple) with a standard deviation. Input limits: m finite; l finite and positive; a finite in [0, l]. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `rotation` takes plain numbers only. It has no uncertain form.
- `local_stiffness_u(e, g, area, iy, iz, j, l)`: the result of `local_stiffness` with a standard deviation. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `global_stiffness` takes plain numbers only. It has no uncertain form.
- `amplify_p_delta_af_u(first_order, p, p_cr)`: the result of `amplify_p_delta_af` with a standard deviation. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. Its domain limit is an error, not a corner or a jump. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `inclined_rotation_u(cos, sin)`: the result of `inclined_rotation` with a standard deviation. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. Its domain limit is an error, not a corner or a jump. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `local_load` takes plain numbers only. It has no uncertain form.
- `projected_load` takes plain numbers only. It has no uncertain form.
- `released_local_stiffness_u(e, a, i, l, release)`: the result of [released_local_stiffness](#released_local_stiffness) with a standard deviation. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. The case comes from the `release` value, not from a number, so it has no corner and no jump. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `timoshenko_local_stiffness_u(e, g, a, a_shear, i, l)`: the result of `timoshenko_local_stiffness` with a standard deviation. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `timoshenko_global_stiffness` takes plain numbers only. It has no uncertain form.
- `released_fixed_end` takes plain numbers only. It has no uncertain form.
- `spring_local_stiffness_u(e, a, i, l, k1, k2)`: the result of `spring_local_stiffness` with a standard deviation. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `spring_fixed_end` takes plain numbers only. It has no uncertain form.
- `fef_thermal_u(e, a, i, alpha, dt, dt_grad, depth)`: the result of [fef_thermal](#fef_thermal) with a standard deviation. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `fef_linear_u(w1, w2, a, b, l)`: the result of [fef_linear](#fef_linear) with a standard deviation. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `fef_axial_uniform_u(n, l)`: the result of [fef_axial_uniform](#fef_axial_uniform) with a standard deviation. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.
- `fef_axial_point_u(p, a, l)`: the result of [fef_axial_point](#fef_axial_point) with a standard deviation. It warns `near_limit` when an input is within 2 standard deviations of the end of its range. It has no corner and no jump: one formula holds inside the limits. An output without a finite slope is unavailable, with a reason; a function with one output gives an error then.

In Go and in Fortran, the global stiffness, load, fixed-end, `section_forces*` and `section_deflection*` functions of this list have the uncertain form too. In Go, `frame3d_amplify_p_delta_af` is `AmplifyPDeltaAF3` and `frame3d_combine` is `Combine3`. The Go names for `frame3d_rotation`, `frame3d_local_stiffness` and `frame3d_global_stiffness` are `Rotation3`, `LocalStiffness3` and `GlobalStiffness3`. The geometric stiffness functions are `LocalGeometricStiffness` and `GlobalGeometricStiffness`; the plane-frame solvers are `SolveWithAxial`, `SolvePDelta` and `SolvePrescribed`. The [Go function table](../../go/README.md#space-frame-and-geometric-stiffness-names) gives the full mapping, including the `U` and `Propagate` forms. In Ada, `truss_solve_imposed` is `Truss_Solve_Imposed`, and `truss_solve` is `Truss_Solve`, in the package `Ricemath_Frame.Trusses`. A function that is not in this list takes plain numbers only. The guide [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

---

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-frame/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
