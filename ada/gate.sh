#!/usr/bin/env bash
# Optional Ada checks. Run from the repository root.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }
ada_checks() {
step "Ada: version matches Cargo.toml and Alire"
python3 -I - <<'ADA_VERSION'
import re
import tomllib
from pathlib import Path

version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
assert tomllib.loads(Path("ada/alire.toml").read_text())["version"] == version
source = Path("ada/src/ricemath_frame.ads").read_text()
assert re.search(r'Version\s*: constant String := "' + re.escape(version) + r'";', source)
ADA_VERSION

# All Ada tools share an output root outside the source tree.
export RICEMATH_ADA_BUILD="$PWD/target/ada"

mkdir -p "$RICEMATH_ADA_BUILD"
cat > "$RICEMATH_ADA_BUILD/frame_tests.ads" <<'ADA_TEST_SOURCE'
with AUnit.Test_Fixtures;

package Frame_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version_Matches_Cargo (Object : in out Test);
   procedure Error_Text (Object : in out Test);
   procedure Constants_And_Types (Object : in out Test);
   procedure Run;
end Frame_Tests;
ADA_TEST_SOURCE
cat > "$RICEMATH_ADA_BUILD/frame_tests.adb" <<'ADA_TEST_SOURCE'
with Ada.Command_Line;
with AUnit;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;

with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Frame;

package body Frame_Tests is
   use AUnit.Assertions;
   use Ricemath_Frame;

   procedure Version_Matches_Cargo (Object : in out Test) is
      pragma Unreferenced (Object);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length >= 8 and then Line (1 .. 8) = "version " then
               Assert
                 (Line = "version = """ & Version & """", "Cargo version");
               Found := True;
               exit;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Cargo version must exist");
   end Version_Matches_Cargo;

   procedure Error_Text (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Assert
        (Display ((Invalid_Input, 1, 1, "l", "r")) = "invalid input l: r",
         "InvalidInput Display");
      Assert
        (Display ((No_Value, 0, 1, "r")) = "no value: r", "NoValue Display");
      Assert
        (Display ((Unstable, 0, 0, 4))
         = "unstable: the stiffness matrix is singular at dof 4",
         "Unstable Display");
      Assert
        (Display ((Unstable, 0, 0, 0))
         = "unstable: the stiffness matrix is singular at dof 0",
         "zero dof");
      Assert
        (Display ((Invalid_Input, 0, 0, "", "")) = "invalid input : ",
         "empty error fields");
      Assert (Display ((Success, 0, 0)) = "", "success has no error");
   end Error_Text;

   generic
      type Real is digits <>;
      with package Numbers is new Ricemath_Frame.Numerics (Real);
      Bits : Positive;
      Minimum_Exponent : Integer;
   procedure Check_Numbers;

   procedure Check_Numbers is
      use Numbers;
      package Results is new Value_Results (Real);
      Good : constant Results.Result := (Success, 0, 0, Real (2.0));
      Bad  : constant Results.Result :=
        (No_Value, 0, 1, (No_Value, 0, 1, "r"));
      Load : constant Linear_Load := (1.0, 2.0, 3.0, 4.0);
   begin
      Assert
        (Zero = 0.0 and One = 1.0 and Two = 2.0 and Half = 0.5,
         "exact constants");
      Assert (Mantissa_Digits = Bits, "significand bits");
      Assert (Epsilon = Real (2.0)**(1 - Bits), "Rust epsilon");
      Assert
        (Max = (Real (2.0) - Epsilon) * Real (2.0)**(1 - Minimum_Exponent),
         "Rust largest finite value");
      Assert
        (Min_Positive = Real (2.0)**Minimum_Exponent,
         "Rust smallest normal value");
      Assert (Pivot_Ulps = 1024.0, "Rust pivot constant");
      Assert
        (Good.Value = 2.0 and Display (Bad.Fault) = "no value: r",
         "result values");
      Assert
        (Release'Pos (Neither) = 0 and Release'Pos (Both) = 3,
         "release order");
      Assert (Load.W1 = 1.0 and Load.B = 4.0, "linear load fields");
   end Check_Numbers;

   procedure Constants_And_Types (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Single is new
        Check_Numbers (Float, Ricemath_Frame.Float32, 24, -126);
      procedure Double is new
        Check_Numbers (Long_Float, Ricemath_Frame.Float64, 53, -1022);
   begin
      Single;
      Double;
   end Constants_And_Types;
   procedure Run is
      package Caller is new AUnit.Test_Caller (Frame_Tests.Test);
      function Suite return AUnit.Test_Suites.Access_Test_Suite;
      function Suite return AUnit.Test_Suites.Access_Test_Suite is
         Result : constant AUnit.Test_Suites.Access_Test_Suite :=
           new AUnit.Test_Suites.Test_Suite;
      begin
         Result.Add_Test
           (Caller.Create
              ("Given Cargo version, When read, Then equal",
               Frame_Tests.Version_Matches_Cargo'Access));
         Result.Add_Test
           (Caller.Create
              ("Given Rust errors, When displayed, Then equal",
               Frame_Tests.Error_Text'Access));
         Result.Add_Test
           (Caller.Create
              ("Given both real types, When instantiated, Then Rust constants",
               Frame_Tests.Constants_And_Types'Access));
         return Result;
      end Suite;
      function Execute is new AUnit.Run.Test_Runner_With_Status (Suite);
      Reporter : AUnit.Reporter.Text.Text_Reporter;
      Status   : AUnit.Status;
      use type AUnit.Status;
   begin
      Status := Execute (Reporter);
      if Status /= AUnit.Success then
         Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
      end if;
   end Run;

end Frame_Tests;
ADA_TEST_SOURCE

step "Ada: build with warnings as errors"
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -P ada/ricemath_frame.gpr -j2
else
  echo "SKIPPED: gprbuild"
fi
step "Ada: gnatformat --check"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "SKIPPED: gnatformat (requires gprbuild)"
elif command -v gnatformat >/dev/null 2>&1; then
  nice -n 10 gnatformat --check ada/src/*.ads ada/src/*.adb "$RICEMATH_ADA_BUILD"/*.ads "$RICEMATH_ADA_BUILD"/*.adb
else
  echo "SKIPPED: gnatformat"
fi
step "Ada: gnatcheck"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "SKIPPED: gnatcheck (requires gprbuild)"
elif command -v gnatcheck >/dev/null 2>&1; then
  nice -n 10 gnatcheck -P ada/ricemath_frame.gpr \
    ada/src/*.ads ada/src/*.adb \
    -o "$RICEMATH_ADA_BUILD/gnatcheck.out" -rules -from=ada/gnatcheck.rules
else
  echo "SKIPPED: gnatcheck"
fi
step "Ada: SPARK silver proofs, level 2"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "SKIPPED: gnatprove (requires gprbuild)"
elif command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -P ada/ricemath_frame.gpr --mode=silver --level=2 \
    --checks-as-errors=on --warnings=error -j2
else
  echo "SKIPPED: gnatprove"
fi
step "Ada: AUnit Float and Long_Float tests"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "SKIPPED: AUnit (requires gprbuild)"
else
  # Resolve AUnit without fetching it or relying on an installation path.
  mkdir -p "$RICEMATH_ADA_BUILD"
  printf 'with "aunit"; project Aunit_Probe is for Source_Dirs use (); end Aunit_Probe;\n' > "$RICEMATH_ADA_BUILD/aunit_probe.gpr"
  if gprbuild -q -P "$RICEMATH_ADA_BUILD/aunit_probe.gpr" >/dev/null 2>&1; then
    cat > "$RICEMATH_ADA_BUILD/ada_tests.gpr" <<ADA_PROJECT
with "aunit";
with "$PWD/ada/ricemath_frame.gpr";
project Ada_Tests is
   for Source_Dirs use (".");
   for Object_Dir use "tests";
   for Exec_Dir use "bin";
   for Main use ("run_tests.adb");
   package Compiler renames Ricemath_Frame.Compiler;
end Ada_Tests;
ADA_PROJECT
    cat > "$RICEMATH_ADA_BUILD/run_tests.adb" <<'ADA_DRIVER'
with Frame_Tests;

procedure Run_Tests is
begin
   Frame_Tests.Run;
end Run_Tests;
ADA_DRIVER
    nice -n 10 gprbuild -p -P "$RICEMATH_ADA_BUILD/ada_tests.gpr" -j2
    "$RICEMATH_ADA_BUILD/bin/run_tests"
  else
    echo "SKIPPED: AUnit"
  fi
fi
}
# End Ada checks

ada_checks
node --input-type=module <<'ADA_GATE_TESTS'
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import test from "node:test";

const gate = readFileSync("ada/gate.sh", "utf8");
const checks = gate.slice(gate.indexOf("ada_checks() {"), gate.indexOf("# End Ada checks"));
function run(prelude) {
  return spawnSync("bash", ["-c", `set -euo pipefail\nstep() { :; }\n${prelude}\n${checks}\nada_checks`], {
    encoding: "utf8",
    timeout: 55000,
  });
}

test("Given no gprbuild, When Ada gate runs, Then all five steps skip", () => {
  const result = run(`command() {
    if [ "$1" = -v ] && [ "$2" = gprbuild ]; then return 1; fi
    builtin command "$@"
  }`);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(result.stdout.match(/^SKIPPED:/gm).length, 5);
  for (const tool of [
    "gprbuild",
    "gnatformat",
    "gnatcheck",
    "gnatprove",
    "AUnit",
  ]) {
    assert.ok(result.stdout.includes(`SKIPPED: ${tool}`), tool);
  }
});

test("Given missing optional tools, When Ada gate runs, Then each skips once", () => {
  const result = run(`command() {
    if [ "$1" = -v ]; then
      case "$2" in
        gnatformat|gnatcheck|gnatprove) return 1;;
      esac
    fi
    builtin command "$@"
  }
  gprbuild() {
    case "$*" in *aunit_probe*) return 1;; esac
    return 0
  }
  nice() { shift 2; "$@"; }`);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(result.stdout.match(/^SKIPPED:/gm).length, 4);
});

test("Given a failed Ada build, When gate runs, Then failure propagates", () => {
  const result = run(`gprbuild() { return 9; }
  nice() { shift 2; "$@"; }`);
  assert.equal(result.status, 9, result.stdout + result.stderr);
});

function sources() {
  return readdirSync("ada", { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => `${entry.parentPath}/${entry.name}`)
    .sort()
    .map((path) => [path, readFileSync(path).toString("hex")]);
}

test("Given AUnit and GNAT, When tests build and run, Then ada stays clean", (context) => {
  if (spawnSync("gprbuild", ["--version"]).error) {
    context.skip("requires gprbuild");
    return;
  }
  const before = sources();
  const result = run("");
  assert.equal(result.status, 0, result.stdout + result.stderr);
  if (spawnSync("gprls", ["-P", "target/ada/aunit_probe.gpr"]).status === 0) {
    assert.match(result.stdout, /Successful Tests:\s+3/);
  }
  assert.deepEqual(sources(), before);
});
ADA_GATE_TESTS
