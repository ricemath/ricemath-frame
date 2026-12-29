//! Given/When/Then: the native Ada 3-D functions agree with Rust bit for bit.

use ricemath_frame::frame3d::{self, Frame3, Member3, MemberLoad3, NodalLoad3, Support3};
use std::path::Path;
use std::process::Command;

const PROJECT: &str = r#"with "../../ada/ricemath_frame.gpr";
project Dump is
   for Source_Dirs use (".");
   for Object_Dir use "obj";
   for Exec_Dir use "bin";
   for Main use ("dump.adb");
   package Compiler is
      for Default_Switches ("Ada") use ("-gnat2022", "-ffp-contract=off");
   end Compiler;
end Dump;
"#;

const PROGRAM: &str = r"with Ada.Text_IO; use Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces; use Interfaces;
with Ricemath_Frame; use Ricemath_Frame;
with Ricemath_Frame.Frame3d;

procedure Dump is
   package N renames Ricemath_Frame.Float64;
   package F is new Ricemath_Frame.Frame3d (Long_Float, N);
   use F;
   function Bits is new Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   procedure Put_Value (X : Long_Float) is
   begin
      Put_Line (Unsigned_64'Image (Bits (X)));
   end Put_Value;
   procedure Put_Matrix (K : Matrix_12) is
   begin
      for Row of K loop
         for X of Row loop
            Put_Value (X);
         end loop;
      end loop;
   end Put_Matrix;
   procedure Put_Array (A : N.Real_Array) is
   begin
      for X of A loop
         Put_Value (X);
      end loop;
   end Put_Array;
   procedure Expect_Success (Fault : Error) is
   begin
      if Fault.Kind /= Success then
         raise Program_Error with Display (Fault);
      end if;
   end Expect_Success;

   Start  : constant N.Vector_3 := [1.0, 1.0, 1.0];
   Finish : constant N.Vector_3 := [3.0, 4.0, 7.0];
   Up     : constant N.Vector_3 := [0.0, 0.0, 1.0];
   Nodes  : aliased constant Node_Array := [Start, Finish];
   Members : aliased constant Member_Array :=
     [0 => (0, 1, 200.0, 80.0, 5.0, 2.0, 3.0, 1.0, Up,
            [11 => True, others => False])];
   Supports : aliased constant Support_Array :=
     [(0, [others => True], [others => 0.0]),
      (1, [others => False], [0.0, 0.0, 2.0, 4.0, 5.0, 6.0])];
   Loads : aliased constant Load_Array :=
     [0 => (1, [-7.0, 2.0, -3.0, 0.5, 0.25, 0.0])];
   Member_Loads : aliased constant Member_Load_Array :=
     [0 => (0, [1 => 2.0, 5 => 1.5, 7 => 2.0, 11 => -1.5, others => 0.0])];
   Item : constant Frame3 :=
     (Nodes'Unchecked_Access, Members'Unchecked_Access,
      Supports'Unchecked_Access, Loads'Unchecked_Access,
      Member_Loads'Unchecked_Access);
   W : N.Real_Array (0 .. 155) := [others => 0.0];
   U, R : N.Real_Array (0 .. 11) := [others => 0.0];
   Axial : N.Real_Array (0 .. 0) := [others => 0.0];
   Ends : Force_Array (0 .. 0);
   Count : Natural;
   First : aliased constant N.Real_Array := [1.0, 2.0];
   Second : aliased constant N.Real_Array := [3.0, 5.0];
   Sum : N.Real_Array (0 .. 1);
begin
   for Row of Rotation (Start, Finish, Up).Value loop
      for X of Row loop
         Put_Value (X);
      end loop;
   end loop;
   Put_Matrix
     (Local_Stiffness (200.0, 80.0, 5.0, 2.0, 3.0, 1.0, 4.0).Value);
   Put_Matrix
     (Global_Stiffness
        (200.0, 80.0, 5.0, 2.0, 3.0, 1.0, Start, Finish, Up).Value);
   Expect_Success (Solve (Item, W, U, R));
   Put_Array (U);
   Put_Array (R);
   Expect_Success (Member_End_Forces (Item, U, Ends));
   for X of Ends (0) loop
      Put_Value (X);
   end loop;
   Expect_Success
     (Solve_P_Delta (Item, 50, 1.0E-10, Axial, W, U, R, Count));
   Put_Array (U);
   Put_Array (R);
   Put_Array (Axial);
   Put_Value (Long_Float (Count));
   Put_Value (Amplify_P_Delta_Af (2.0, 30.0, 100.0).Value);
   Expect_Success
     (Combine
        ([First'Unchecked_Access, Second'Unchecked_Access], [0.3, -0.7], Sum));
   Put_Array (Sum);
end Dump;
";

fn expected() -> Vec<f64> {
    let (start, end, up) = ([1.0, 1.0, 1.0], [3.0, 4.0, 7.0], [0.0, 0.0, 1.0]);
    let mut out = Vec::new();
    out.extend_from_slice(frame3d::rotation(start, end, up).unwrap().as_flattened());
    let local = frame3d::local_stiffness(200.0, 80.0, 5.0, 2.0, 3.0, 1.0, 4.0).unwrap();
    out.extend_from_slice(local.as_flattened());
    let (e, g, area, iy, iz, j) = (200.0, 80.0, 5.0, 2.0, 3.0, 1.0);
    let section = frame3d::Section3 {
        e,
        g,
        area,
        iy,
        iz,
        j,
    };
    let global = frame3d::global_stiffness(section, start, end, up).unwrap();
    out.extend_from_slice(global.as_flattened());

    let nodes = [start, end];
    let mut release = [false; 12];
    release[11] = true;
    let members = [Member3 {
        start: 0,
        end: 1,
        e: 200.0,
        g: 80.0,
        area: 5.0,
        iy: 2.0,
        iz: 3.0,
        j: 1.0,
        up,
        release,
    }];
    let supports = [
        Support3 {
            node: 0,
            fixed: [true; 6],
            spring: [0.0; 6],
        },
        Support3 {
            node: 1,
            fixed: [false; 6],
            spring: [0.0, 0.0, 2.0, 4.0, 5.0, 6.0],
        },
    ];
    let loads = [NodalLoad3 {
        node: 1,
        load: [-7.0, 2.0, -3.0, 0.5, 0.25, 0.0],
    }];
    let mut fef = [0.0; 12];
    (fef[1], fef[5], fef[7], fef[11]) = (2.0, 1.5, 2.0, -1.5);
    let member_loads = [MemberLoad3 { member: 0, fef }];
    let frame = Frame3 {
        nodes: &nodes,
        members: &members,
        supports: &supports,
        loads: &loads,
        member_loads: &member_loads,
    };
    let (mut work, mut u, mut r) = ([0.0; 156], [0.0; 12], [0.0; 12]);
    frame3d::solve(&frame, &mut work, &mut u, &mut r).unwrap();
    out.extend_from_slice(&u);
    out.extend_from_slice(&r);
    let mut ends = [[0.0; 12]];
    frame3d::member_end_forces(&frame, &u, &mut ends).unwrap();
    out.extend_from_slice(&ends[0]);
    let mut axial = [0.0];
    let count =
        frame3d::solve_p_delta(&frame, 50, 1.0e-10, &mut axial, &mut work, &mut u, &mut r).unwrap();
    out.extend_from_slice(&u);
    out.extend_from_slice(&r);
    out.extend_from_slice(&axial);
    out.push(f64::from(u32::try_from(count).unwrap()));
    out.push(frame3d::amplify_p_delta_af(2.0, 30.0, 100.0).unwrap());
    let cases: [&[f64]; 2] = [&[1.0, 2.0], &[3.0, 5.0]];
    let mut sum = [0.0; 2];
    frame3d::combine(&cases, &[0.3, -0.7], &mut sum).unwrap();
    out.extend_from_slice(&sum);
    out
}

// Given the Ada library, when each 3-D function runs, then every bit equals Rust.
#[test]
fn ada_matches_rust() {
    let version = Command::new("gprbuild")
        .arg("--version")
        .output()
        .unwrap_or_else(|error| {
            panic!("gprbuild is required to run the Ada package tests: {error}");
        });
    assert!(
        version.status.success(),
        "gprbuild --version failed: {version:?}"
    );
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/ada-frame3d");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("dump.gpr"), PROJECT).unwrap();
    std::fs::write(dir.join("dump.adb"), PROGRAM).unwrap();
    let built = Command::new("gprbuild")
        .args(["-q", "-p", "-j2", "-P"])
        .arg(dir.join("dump.gpr"))
        .env("RICEMATH_ADA_BUILD", dir.join("lib"))
        .output()
        .unwrap();
    assert!(built.status.success(), "{built:?}");
    let output = Command::new(dir.join("bin/dump")).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let got: Vec<u64> = String::from_utf8(output.stdout)
        .unwrap()
        .split_whitespace()
        .map(|word| word.parse().unwrap())
        .collect();
    let want: Vec<u64> = expected().iter().map(|v| v.to_bits()).collect();
    assert_eq!(got, want);
}
