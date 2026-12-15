with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Numerics.Elementary_Functions;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Fixture_Reader;
with Interfaces;
with Replay_Helper;
with Ricemath_Frame.Libm;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Interfaces;
   package Libm renames Ricemath_Frame.Libm;

   --  The data rows of each file, counted by the Go reader of go/ on the
   --  same files (go/internal/fixture, header and comment lines skipped).
   Rows_F64 : constant := 2449;
   Rows_F32 : constant := 2353;

   function Path (Name : String) return String is
     ("tests/fixtures/" & Name);

   procedure Row_Counts (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Assert
        (Fixture_Reader.Count_Rows (Path ("values.tsv")) = Rows_F64,
         "values.tsv rows");
      Assert
        (Fixture_Reader.Count_Rows (Path ("values_f32.tsv")) = Rows_F32,
         "values_f32.tsv rows");
   end Row_Counts;

   procedure Bad_Row_Names_Line (Object : in out Test) is
      pragma Unreferenced (Object);
      File : Ada.Text_IO.File_Type;
      Name : constant String := "target/ada/bad_fixture.tsv";
      Seen : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Name);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         Seen := Fixture_Reader.Count_Rows (Name) = 0;
      exception
         when E : Fixture_Reader.Fixture_Error =>
            Seen :=
              Ada.Strings.Fixed.Index
                (Ada.Exceptions.Exception_Message (E), ":5:") > 0;
      end;
      Assert (Seen, "the error names line 5");
   end Bad_Row_Names_Line;

   --  A fixed sweep of bit patterns (a linear congruential generator).
   function Next (State : Unsigned_64) return Unsigned_64 is
     (State * 6364136223846793005 + 1442695040888963407);

   procedure Sqrt_Bits (Object : in out Test) is
      pragma Unreferenced (Object);
      State : Unsigned_64 := 1;
      Count : Natural := 0;
   begin
      for I in 1 .. 200_000 loop
         State := Next (State);
         declare
            --  A positive finite or subnormal f64, and an f32.
            B64 : constant Unsigned_64 := State and 16#7FFF_FFFF_FFFF_FFFF#;
            X64 : constant Long_Float := Libm.From_Bits (B64);
            B32 : constant Unsigned_32 :=
              Unsigned_32 (Shift_Right (State, 33)) and 16#7FFF_FFFF#;
            X32 : constant Float := Libm.From_Bits (B32);
         begin
            if X64 = X64 and then abs X64 <= Long_Float'Last then
               Assert
                 (Libm.Bits (Libm.Sqrt (X64))
                  = Libm.Bits (Ada.Numerics.Long_Elementary_Functions.Sqrt (X64)),
                  "sqrt f64 bits " & B64'Image);
               Count := Count + 1;
            end if;
            if X32 = X32 and then abs X32 <= Float'Last then
               Assert
                 (Libm.Bits (Libm.Sqrtf (X32))
                  = Libm.Bits (Ada.Numerics.Elementary_Functions.Sqrt (X32)),
                  "sqrtf bits " & B32'Image);
            end if;
         end;
      end loop;
      Assert (Count > 0, "sweep ran");
      Assert
        (Libm.Bits (Libm.Sqrt (Libm.From_Bits (16#7FF0_0000_0000_0000#)))
         = 16#7FF0_0000_0000_0000#,
         "infinity");
      Assert (Libm.Bits (Libm.Sqrt (0.0)) = 0, "zero");
      Assert (Libm.Bits (Libm.Sqrt (4.0)) = Libm.Bits (2.0), "four");
   end Sqrt_Bits;

   procedure Hypot_Checks (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Assert (Libm.Hypot (3.0, 4.0) = 5.0, "3 4 5");
      Assert (Libm.Hypotf (3.0, 4.0) = 5.0, "3 4 5 f32");
      Assert (Libm.Hypot (-3.0, 4.0) = 5.0, "sign");
      Assert (Libm.Hypot (0.0, 0.0) = 0.0, "zero");
      Assert
        (Libm.Hypot (1.0E300, 1.0E300) > 1.4E300
         and then Libm.Hypot (1.0E300, 1.0E300) < 1.5E300,
         "no overflow of the squares");
      Assert
        (Libm.Hypot (1.0E-300, 1.0E-300) > 1.4E-300
         and then Libm.Hypot (1.0E-300, 1.0E-300) < 1.5E-300,
         "no underflow of the squares");
      Assert (Libm.Hypotf (1.0E30, 1.0E30) > 1.4E30, "f32 large");
   end Hypot_Checks;

   procedure Replay_Rules (Object : in out Test) is
      pragma Unreferenced (Object);
      Rows : constant Fixture_Reader.Field_Vectors.Vector :=
        Fixture_Reader.Read_Rows (Path ("values.tsv"));
      Value_Rows : Natural := 0;
      Bits_Ok : constant Boolean :=
        Replay_Helper.Same_Bits (Fixture_Reader.Quiet_Nan, Fixture_Reader.Quiet_Nan);
   begin
      Assert (Bits_Ok, "equal bits");
      for Line of Rows loop
         declare
            R : constant Fixture_Reader.Row := Fixture_Reader.Decode (Line, "row");
            use type Ada.Strings.Unbounded.Unbounded_String;
         begin
            if R.Error = Ada.Strings.Unbounded.Null_Unbounded_String then
               Value_Rows := Value_Rows + 1;
               --  The oracle value accepts itself, and its own x route.
               Assert
                 (Replay_Helper.Accepts (R, R.O, 2.0**(-52), 2.0**(-1022)),
                  "a row accepts its oracle value");
               Assert
                 (Replay_Helper.Accepts_X (R, R.O, 2.0**(-52), 2.0**(-1022)),
                  "route X on the oracle value");
            end if;
         end;
      end loop;
      Assert (Value_Rows > 0 and Value_Rows < Natural (Rows.Length), "error rows exist");
      Assert
        (not Replay_Helper.Within (Fixture_Reader.Quiet_Nan, 1.0),
         "NaN is never within the bound");
   end Replay_Rules;

   procedure Run is
      package Caller is new AUnit.Test_Caller (Fixture_Tests.Test);
      function Suite return AUnit.Test_Suites.Access_Test_Suite;
      function Suite return AUnit.Test_Suites.Access_Test_Suite is
         Result : constant AUnit.Test_Suites.Access_Test_Suite :=
           new AUnit.Test_Suites.Test_Suite;
      begin
         Result.Add_Test
           (Caller.Create
              ("Given fixture files, When read, Then rows equal the Go reader",
               Row_Counts'Access));
         Result.Add_Test
           (Caller.Create
              ("Given a bad row, When read, Then the error names the line",
               Bad_Row_Names_Line'Access));
         Result.Add_Test
           (Caller.Create
              ("Given test values, When sqrt runs, Then it gives IEEE bits",
               Sqrt_Bits'Access));
         Result.Add_Test
           (Caller.Create
              ("Given hypot cases, When run, Then ranges hold",
               Hypot_Checks'Access));
         Result.Add_Test
           (Caller.Create
              ("Given fixture rows, When replayed, Then the rules accept",
               Replay_Rules'Access));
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
