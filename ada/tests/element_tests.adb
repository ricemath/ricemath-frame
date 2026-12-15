with Ada.Command_Line;
with Ada.Text_IO;
with Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with AUnit;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Fixture_Reader;   use Fixture_Reader;
with Replay_Rules;
with Ricemath_Frame.Element;
with Ricemath_Frame.Fixed_End;

package body Element_Tests is
   use Ricemath_Frame;
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      Path : String;
   package Replay_Cases is
      procedure Run;
   end Replay_Cases;
   package body Replay_Cases is
      function Load return Table;
      function Load return Table is
         use Ada.Strings.Unbounded;
         File : Ada.Text_IO.File_Type;
         Text : Unbounded_String :=
           To_Unbounded_String
             ("f"
              & ASCII.HT
              & "a"
              & ASCII.HT
              & "e"
              & ASCII.HT
              & "o"
              & ASCII.HT
              & "s"
              & ASCII.HT
              & "k"
              & ASCII.HT
              & "x"
              & ASCII.LF);
      begin
         if Path (Path'First .. Path'First + 9) /= "tests/data" then
            return Read (Path);
         end if;
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
         end loop;
         Ada.Text_IO.Close (File);
         return Parse (To_String (Text), Path);
      end Load;
      package E is new Ricemath_Frame.Element (Real, N);
      package F is new Ricemath_Frame.Fixed_End (Real, N);
      package Scalar is new Value_Results (Real);
      Source     : constant Table := Load;
      Ys, Bounds : array (1 .. Row_Count (Source)) of Long_Float :=
        [others => 0.0];
      Counts     : array (0 .. 8) of Natural := [others => 0];
      type Name_Access is access constant String;
      Names      : constant array (0 .. 8) of Name_Access :=
        [new String'("frame_local_stiffness"),
         new String'("frame_global_stiffness"),
         new String'("truss_global_stiffness"),
         new String'("fef_uniform"),
         new String'("fef_partial_uniform"),
         new String'("fef_point"),
         new String'("fef_couple"),
         new String'("frame_local_geometric_stiffness"),
         new String'("frame_global_geometric_stiffness")];
      function Failure (F : Error) return Scalar.Result;
      function Failure (F : Error) return Scalar.Result is
      begin
         return R : Scalar.Result (F.Kind, F.Name_Length, F.Reason_Length) do
            R.Fault := F;
         end return;
      end Failure;
      function Evaluate (Kind : Natural; Text : String) return Scalar.Result;
      function Evaluate (Kind : Natural; Text : String) return Scalar.Result is
         A           : array (0 .. 7) of Real := [others => 0.0];
         First       : Positive := Text'First;
         Last        : Natural;
         Entry_Index : Natural;
         function Pick (R : E.Matrix_6_Results.Result) return Scalar.Result;
         function Pick (R : E.Matrix_6_Results.Result) return Scalar.Result is
         begin
            if R.Kind /= Success then
               return Failure (R.Fault);
            end if;
            return
              (Success, 0, 0, R.Value (Entry_Index / 6, Entry_Index mod 6));
         end Pick;
      begin
         for J in A'Range loop
            Last := Ada.Strings.Fixed.Index (Text, ",", First);
            if Last = 0 then
               Last := Text'Last + 1;
            end if;
            A (J) := Real (To_Float (Text (First .. Last - 1)));
            exit when Last > Text'Last;
            First := Last + 1;
         end loop;
         Entry_Index := Natural (A (0));
         case Kind is
            when 0      =>
               return
                 Pick (E.Frame_Local_Stiffness (A (1), A (2), A (3), A (4)));

            when 1      =>
               return
                 Pick
                   (E.Frame_Global_Stiffness
                      (A (1), A (2), A (3), [A (4), A (5)], [A (6), A (7)]));

            when 7      =>
               return Pick (E.Frame_Local_Geometric_Stiffness (A (1), A (2)));

            when 8      =>
               return
                 Pick
                   (E.Frame_Global_Geometric_Stiffness
                      (A (1), [A (2), A (3)], [A (4), A (5)]));

            when 2      =>
               declare
                  R : constant E.Matrix_4_Results.Result :=
                    E.Truss_Global_Stiffness
                      (A (1), A (2), [A (3), A (4)], [A (5), A (6)]);
               begin
                  if R.Kind /= Success then
                     return Failure (R.Fault);
                  end if;
                  return
                    (Success,
                     0,
                     0,
                     R.Value (Entry_Index / 4, Entry_Index mod 4));
               end;

            when others =>
               declare
                  R : constant F.Results.Result :=
                    (case Kind is
                       when 3      => F.Fef_Uniform (A (1), A (2)),
                       when 4      =>
                         F.Fef_Partial_Uniform (A (1), A (2), A (3), A (4)),
                       when 5      => F.Fef_Point (A (1), A (2), A (3)),
                       when others => F.Fef_Couple (A (1), A (2), A (3)));
               begin
                  if R.Kind /= Success then
                     return Failure (R.Fault);
                  end if;
                  return (Success, 0, 0, R.Value (Entry_Index));
               end;
         end case;
      end Evaluate;
      procedure Check_Row (Row, Kind : Natural);
      procedure Check_Row (Row, Kind : Natural) is
         R          : constant Scalar.Result :=
           Evaluate (Kind, Field (Source, Row, 2));
         Expected   : constant String := Field (Source, Row, 3);
         Label_Text : constant String :=
           Path & Natural'Image (Row) & Names (Kind).all;
         Bnd        : constant Long_Float :=
           (if Expected /= "-"
            then 0.0
            else
              Replay_Rules.Bound
                (To_Float (Field (Source, Row, 6)),
                 Long_Float (N.Epsilon),
                 To_Float (Field (Source, Row, 5)),
                 Long_Float (N.Min_Positive)));
      begin
         if Expected /= "-" then
            if Expected = "NoValue" then
               Assert (R.Kind = No_Value, Label_Text);
            else
               Assert (R.Kind = Invalid_Input, Label_Text);
               Assert
                 (Expected = "InvalidInput:" & R.Fault.Name
                  or else Expected = R.Fault.Name,
                  Label_Text & " name");
            end if;
         else
            Assert (R.Kind = Success, Label_Text & " success");
            Assert
              (Replay_Rules.Route_O_Ok
                 (Long_Float (R.Value),
                  To_Float (Field (Source, Row, 4)),
                  Bnd),
               Label_Text & " O");
            Ys (Row) := Long_Float (R.Value);
            Bounds (Row) := Bnd;
            if Column (Source, "mono") /= 0
              and then Field (Source, Row, 8) /= "-"
            then
               for Prev in reverse 1 .. Row - 1 loop
                  if Field (Source, Prev, 9) = Field (Source, Row, 9) then
                     Assert
                       (Replay_Rules.Mono_Ok
                          (Field (Source, Row, 8),
                           Ys (Prev),
                           Bounds (Prev),
                           Ys (Row),
                           Bnd),
                        Label_Text & " P");
                     exit;
                  end if;
               end loop;
            end if;
            if not Is_Absent (Field (Source, Row, 7)) then
               Assert
                 (Replay_Rules.Route_X_Ok
                    (Long_Float (R.Value),
                     To_Float (Field (Source, Row, 7)),
                     To_Float (Field (Source, Row, 4)),
                     Bnd),
                  Label_Text & " X");
            end if;
         end if;
      end Check_Row;
      procedure Run is
      begin
         for Row in 1 .. Row_Count (Source) loop
            for K in Names'Range loop
               if Field (Source, Row, 1) = Names (K).all then
                  Counts (K) := Counts (K) + 1;
                  Check_Row (Row, K);
               end if;
            end loop;
         end loop;
         if Counts (7) > 0 then
            Assert (Counts (7) + Counts (8) = 45, "geometric rows");
            return;
         end if;
         Assert
           (Counts (0) = (if Real'Machine_Mantissa = 24 then 331 else 366),
            "local count");
         Assert
           (Counts (1) = (if Real'Machine_Mantissa = 24 then 401 else 436),
            "global count");
         Assert
           (Counts (2) = 132
            and Counts (4) = 39
            and Counts (5) = 44
            and Counts (6) = 31,
            "load and truss counts");
         Assert
           (Counts (3) = (if Real'Machine_Mantissa = 24 then 27 else 32),
            "uniform count");
      end Run;
   end Replay_Cases;
   procedure Replay (Object : in out Test) is
      pragma Unreferenced (Object);
      package Single is new
        Replay_Cases (Float, Float32, "tests/fixtures/values_f32.tsv");
      package Double is new
        Replay_Cases (Long_Float, Float64, "tests/fixtures/values.tsv");
      package Geo32 is new
        Replay_Cases (Float, Float32, "tests/data/geometric_f32.tsv");
      package Geo64 is new
        Replay_Cases (Long_Float, Float64, "tests/data/geometric.tsv");
   begin
      Single.Run;
      Double.Run;
      Geo32.Run;
      Geo64.Run;
   end Replay;
   procedure Properties (Object : in out Test) is
      pragma Unreferenced (Object);
      package E is new Ricemath_Frame.Element (Long_Float, Float64);
      package F is new Ricemath_Frame.Fixed_End (Long_Float, Float64);
      K : constant E.Matrix_6 :=
        E.Frame_Global_Stiffness
          (2.0E8, 4.0E-3, 8.0E-5, [0.0, 0.0], [3.0, 4.0])
          .Value;
      U : constant Float64.Vector_6 := F.Fef_Uniform (3.0, 2.0).Value;
      P : constant Float64.Vector_6 :=
        F.Fef_Partial_Uniform (3.0, 0.0, 2.0, 2.0).Value;
   begin
      for R in 0 .. 5 loop
         for C in 0 .. 5 loop
            Assert (K (R, C) = K (C, R), "symmetry");
         end loop;
         Assert
           (abs (K (R, 0) + K (R, 1) + K (R, 3) + K (R, 4)) < 1.0E-4,
            "translation");
         Assert
           (abs (K (R, 2) - 4.0 * K (R, 3) + 3.0 * K (R, 4) + K (R, 5))
            < 1.0E-4,
            "rotation");
         Assert (abs (P (R) - U (R)) < 1.0E-14, "full partial load");
      end loop;
   end Properties;
   procedure Run is
      package Caller is new AUnit.Test_Caller (Test);
      function Suite return AUnit.Test_Suites.Access_Test_Suite;
      function Suite return AUnit.Test_Suites.Access_Test_Suite is
         S : constant AUnit.Test_Suites.Access_Test_Suite :=
           new AUnit.Test_Suites.Test_Suite;
      begin
         S.Add_Test
           (Caller.Create
              ("Given fixtures, When replayed, Then values and errors pass",
               Replay'Access));
         S.Add_Test
           (Caller.Create
              ("Given mechanics, When transformed, Then properties hold",
               Properties'Access));
         return S;
      end Suite;
      function Execute is new AUnit.Run.Test_Runner_With_Status (Suite);
      Reporter : AUnit.Reporter.Text.Text_Reporter;
      use type AUnit.Status;
   begin
      if Execute (Reporter) /= AUnit.Success then
         Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
      end if;
   end Run;
end Element_Tests;
