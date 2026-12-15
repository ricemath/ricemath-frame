with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Fixture_Reader;
with Replay_Rules;
with Ricemath_Frame.Float_Helpers;
with Ricemath_Frame.Libm;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   use type Interfaces.Unsigned_64;

   --  The row counts of the Go reader (go test, TestFixtureRows).
   F64_Rows : constant := 2449;
   F32_Rows : constant := 2353;

   procedure Row_Counts (Object : in out Test) is
      pragma Unreferenced (Object);
      Wide   : constant Table := Read ("tests/fixtures/values.tsv");
      Narrow : constant Table := Read ("tests/fixtures/values_f32.tsv");
   begin
      Assert (Row_Count (Wide) = F64_Rows, "float64 rows");
      Assert (Row_Count (Narrow) = F32_Rows, "float32 rows");
      Assert (Column (Wide, "function") = 1, "function column");
      Assert (Column (Wide, "group") = 9, "group column");
      Assert (Column (Wide, "none") = 0, "absent column");
      for Row in 1 .. Row_Count (Wide) loop
         Assert (Field (Wide, Row, 3)'Length > 0, "no empty error field");
      end loop;
   end Row_Counts;

   procedure Bad_Rows (Object : in out Test) is
      pragma Unreferenced (Object);
      Seen : Boolean := False;
   begin
      begin
         declare
            Dummy : constant Table := Parse ("a" & ASCII.HT & "b" & ASCII.LF
              & "# note" & ASCII.LF & "1" & ASCII.LF, "sample");
         begin
            Assert (Row_Count (Dummy) = 0, "unreachable");
         end;
      exception
         when Error : Fixture_Error =>
            Seen := True;
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (Error), "sample:3:") = 1,
               "the error names the line");
      end;
      Assert (Seen, "a short row raises");
      Seen := False;
      begin
         declare
            Dummy : constant Table := Parse ("# only", "empty");
         begin
            Assert (Row_Count (Dummy) = 0, "unreachable");
         end;
      exception
         when Fixture_Error =>
            Seen := True;
      end;
      Assert (Seen, "no header raises");
   end Bad_Rows;

   procedure Values_And_Rules (Object : in out Test) is
      pragma Unreferenced (Object);
      use Replay_Rules;
      package Single is new Ricemath_Frame.Float_Helpers (Float);
      package Double is new Ricemath_Frame.Float_Helpers (Long_Float);
      Nan : constant Long_Float := To_Float ("nan");
   begin
      Assert (To_Float ("2.4e-27") = 2.4E-27, "exponent without point");
      Assert (To_Float ("-0.5") = -0.5, "negative");
      Assert (not Is_Finite (To_Float ("inf")), "inf");
      Assert (To_Float ("-inf") < 0.0, "-inf");
      Assert (Nan /= Nan, "nan");
      Assert (Is_Absent ("-") and not Is_Absent ("0"), "absent");
      Assert (Within (1.0, 1.0) and not Within (Nan, 1.0), "within");
      Assert (Route_O_Ok (1.0, 1.5, 0.5), "route O");
      Assert (not Route_O_Ok (1.0, 1.6, 0.5), "route O fails");
      Assert (Route_X_Ok (1.0, 2.0, 1.5, 0.5), "route X");
      Assert (Mono_Ok ("up", 1.0, 0.0, 1.0, 0.0), "flat is monotonic");
      Assert (not Mono_Ok ("down", 1.0, 0.0, 2.0, 0.0), "step against");
      Assert (Same_Bits (Nan, Nan) and not Same_Bits (0.0, -0.0), "bits");
      Assert (Double.Abs_Of (-3.0) = 3.0 and Single.Abs_Of (-3.0) = 3.0,
              "abs");
      Assert (Double.Hypot (3.0, 4.0) = 5.0, "hypot");
      Assert (Single.Sqrt (4.0) = 2.0 and Double.Sqrt (9.0) = 3.0, "sqrt");
      Assert (Single.Is_Finite (1.0) and not Double.Is_Finite (Nan),
              "finite");
   end Values_And_Rules;

   function Is_Finite (X : Long_Float) return Boolean
   is (X = X and then abs X <= Long_Float'Last);

   procedure Libm_Bits (Object : in out Test) is
      pragma Unreferenced (Object);
      use Ricemath_Frame;
      Source : constant Table := Read ("ada/tests/libm_vectors.tsv");
      Checked : Natural := 0;
   begin
      Assert (Row_Count (Source) > 1000, "vector rows");
      for Row in 1 .. Row_Count (Source) loop
         declare
            Kind : constant String := Field (Source, Row, 1);
            Xb   : constant Long_Long_Unsigned := Hex_Bits (Field (Source, Row, 2));
            Yb   : constant Long_Long_Unsigned := Hex_Bits (Field (Source, Row, 3));
            Want : constant Long_Long_Unsigned := Hex_Bits (Field (Source, Row, 4));
            Got  : Long_Long_Unsigned;
         begin
            Got := Libm_Test_Support.Run (Kind, Xb, Yb);
            Assert
              (Libm_Test_Support.Same (Kind, Got, Want),
               "row" & Row'Image & " " & Kind & ": bits differ");
            Checked := Checked + 1;
         end;
      end loop;
      Assert (Checked = Row_Count (Source), "every vector checked");
   end Libm_Bits;

   procedure Run is
      package Caller is new AUnit.Test_Caller (Fixture_Tests.Test);
      function Suite return AUnit.Test_Suites.Access_Test_Suite;
      function Suite return AUnit.Test_Suites.Access_Test_Suite is
         Result : constant AUnit.Test_Suites.Access_Test_Suite :=
           new AUnit.Test_Suites.Test_Suite;
      begin
         Result.Add_Test
           (Caller.Create
              ("Given each fixture file, When read, Then the Go row count",
               Row_Counts'Access));
         Result.Add_Test
           (Caller.Create
              ("Given a bad row, When parsed, Then the error names the line",
               Bad_Rows'Access));
         Result.Add_Test
           (Caller.Create
              ("Given special values, When parsed, Then the Rust rules",
               Values_And_Rules'Access));
         Result.Add_Test
           (Caller.Create
              ("Given libm vectors, When ported code runs, Then Rust bits",
               Libm_Bits'Access));
         return Result;
      end Suite;
      function Execute is new AUnit.Run.Test_Runner_With_Status (Suite);
      Reporter : AUnit.Reporter.Text.Text_Reporter;
      use type AUnit.Status;
   begin
      if Execute (Reporter) /= AUnit.Success then
         Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
      end if;
   end Run;
end Fixture_Tests;
