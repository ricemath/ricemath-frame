with Ada.Text_IO;
with Ada.Characters.Handling;
with Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Replay_Rules;
with Ricemath_Frame.Releases;
with Ricemath_Frame.Projection;

package body Release_Tests is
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
         File   : Ada.Text_IO.File_Type;
         Header : String := "f a e o s k x" & ASCII.LF;
         Text   : Unbounded_String;
      begin
         if Path (Path'First .. Path'First + 9) /= "tests/data" then
            return Read (Path);
         end if;
         for C of Header loop
            if C = ' ' then
               C := ASCII.HT;
            end if;
         end loop;
         Text := To_Unbounded_String (Header);
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
         end loop;
         Ada.Text_IO.Close (File);
         return Parse (To_String (Text), Path);
      end Load;
      package F is new Ricemath_Frame.Releases (Real, N);
      package P is new Ricemath_Frame.Projection (Real, N);
      package Scalar is new Value_Results (Real);
      Source        : constant Table := Load;
      Ys, Bounds    : array (1 .. Row_Count (Source)) of Long_Float :=
        [others => 0.0];
      type Operation is
        (Local_Load, Projected_Load, Released_Local_Stiffness,
         Released_Fixed_End, Timoshenko_Local_Stiffness,
         Timoshenko_Global_Stiffness, Spring_Local_Stiffness,
         Spring_Fixed_End);
      type Count_Array is array (Operation) of Natural;
      Counts : Count_Array := [others => 0];
      function Name (Kind : Operation) return String
      is (Ada.Characters.Handling.To_Lower (Kind'Image));
      function Failure (F : Error) return Scalar.Result
      is (if F.Kind = Invalid_Input
          then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
          else (No_Value, 0, F.Reason_Length, F));
      function Evaluate (Kind : Operation; Text : String) return Scalar.Result;
      function Evaluate (Kind : Operation; Text : String) return Scalar.Result
      is
         A        : array (0 .. 11) of Real := [others => 0.0];
         Separator : constant String :=
           (if Ada.Strings.Fixed.Index (Text, ",") > 0 then "," else " ");
         First    : Positive := Text'First;
         Last     : Natural;
         Entry_No : Natural;
         function Pick (R : F.El.Matrix_6_Results.Result) return Scalar.Result
         is (if R.Kind /= Success
             then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No / 6, Entry_No mod 6)));
         function Pick (R : P.Results.Result) return Scalar.Result
         is (if R.Kind /= Success then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No)));
         function Pick (R : F.Results.Result) return Scalar.Result
         is (if R.Kind /= Success then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No)));
      begin
         for J in A'Range loop
            Last := Ada.Strings.Fixed.Index (Text, Separator, First);
            if Last = 0 then
               Last := Text'Last + 1;
            end if;
            A (J) := Real (To_Float (Text (First .. Last - 1)));
            exit when Last > Text'Last;
            First := Last + 1;
         end loop;
         Entry_No := Natural (A (0));
         return
           (case Kind is
              when Local_Load => Pick (P.Local_Load
                (A (1), A (2), [A (3), A (4)], [A (5), A (6)])),
              when Projected_Load => Pick (P.Projected_Load
                (A (1), [A (2), A (3)], [A (4), A (5)])),
              when Released_Local_Stiffness => Pick
                (F.Released_Local_Stiffness (A (1), A (2), A (3), A (4),
                 N.Release'Val (Integer (A (5))))),
              when Released_Fixed_End => Pick (F.Released_Fixed_End
                (A (1), [A (3), A (4), A (5), A (6), A (7), A (8)],
                 N.Release'Val (Integer (A (2))))),
              when Timoshenko_Local_Stiffness => Pick
                (F.Timoshenko_Local_Stiffness
                 (A (1), A (2), A (3), A (4), A (5), A (6))),
              when Timoshenko_Global_Stiffness => Pick
                (F.Timoshenko_Global_Stiffness (A (1), A (2), A (3), A (4),
                 A (5), [A (6), A (7)], [A (8), A (9)])),
              when Spring_Local_Stiffness => Pick
                (F.Spring_Local_Stiffness
                 (A (1), A (2), A (3), A (4), A (5), A (6))),
              when Spring_Fixed_End => Pick (F.Spring_Fixed_End
                (A (1), A (2), A (3), A (4), A (5),
                 [A (6), A (7), A (8), A (9), A (10), A (11)])));
      end Evaluate;
      procedure Check_Row (Row : Natural; Kind : Operation);
      procedure Check_Row (Row : Natural; Kind : Operation) is
         function Col (J : Positive) return String
         is (Field (Source, Row, J));
         function Num (J : Positive) return Long_Float
         is (To_Float (Col (J)));
         R        : constant Scalar.Result := Evaluate (Kind, Col (2));
         Expected : constant String := Col (3);
         Label    : constant String :=
           Path & Natural'Image (Row) & Name (Kind);
         Bnd      : constant Long_Float :=
           (if Expected /= "-"
            then 0.0
            else
              Replay_Rules.Bound
                (Num (6),
                 Long_Float (N.Epsilon),
                 Num (5),
                 Long_Float (N.Min_Positive)));
      begin
         if Expected /= "-" then
            if Expected = "NoValue" then
               Assert (R.Kind = No_Value, Label);
            else
               Assert (R.Kind = Invalid_Input, Label);
               Assert
                 (Expected = "InvalidInput:" & R.Fault.Name
                  or else Expected = R.Fault.Name,
                  Label & " name");
            end if;
         else
            Assert (R.Kind = Success, Label & " success");
            Assert
              (Replay_Rules.Route_O_Ok (Long_Float (R.Value), Num (4), Bnd),
               Label & " O");
            Ys (Row) := Long_Float (R.Value);
            Bounds (Row) := Bnd;
            if Column (Source, "mono") /= 0 and then Col (8) /= "-" then
               for Prev in reverse 1 .. Row - 1 loop
                  if Field (Source, Prev, 9) = Col (9) then
                     Assert
                       (Replay_Rules.Mono_Ok
                          (Col (8), Ys (Prev), Bounds (Prev), Ys (Row), Bnd),
                        Label & " P");
                     exit;
                  end if;
               end loop;
            end if;
            if not Is_Absent (Col (7)) then
               Assert
                 (Replay_Rules.Route_X_Ok
                    (Long_Float (R.Value), Num (7), Num (4), Bnd),
                  Label & " X");
            end if;
         end if;
      end Check_Row;
      procedure Run is
      begin
         for Row in 1 .. Row_Count (Source) loop
            for K in Operation loop
               if Field (Source, Row, 1) = Name (K) then
                  Counts (K) := Counts (K) + 1;
                  Check_Row (Row, K);
               end if;
            end loop;
         end loop;
         if Ada.Strings.Fixed.Index (Path, "semi_rigid") > 0 then
            Assert (Counts = [0, 0, 0, 0, 0, 0, 45, 15], "spring rows");
         elsif Ada.Strings.Fixed.Index (Path, "timoshenko") > 0 then
            Assert (Counts = [0, 0, 0, 0, 217, 637, 0, 0], "shear rows");
         else
            Assert (Counts = [9, 11, 578, 122, 0, 0, 0, 0], "rows");
         end if;
      end Run;
   end Replay_Cases;
   procedure Replay (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package Single is new
        Replay_Cases (Float, Float32, "tests/fixtures/values_f32.tsv");
      package Double is new
        Replay_Cases (Long_Float, Float64, "tests/fixtures/values.tsv");
      package Spring32 is new
        Replay_Cases (Float, Float32, "tests/data/semi_rigid_f32.tsv");
      package Spring64 is new
        Replay_Cases (Long_Float, Float64, "tests/data/semi_rigid.tsv");
      package Shear32 is new
        Replay_Cases (Float, Float32, "tests/data/timoshenko_f32.tsv");
      package Shear64 is new
        Replay_Cases (Long_Float, Float64, "tests/data/timoshenko.tsv");
   begin
      Single.Run;
      Double.Run;
      Spring32.Run;
      Spring64.Run;
      Shear32.Run;
      Shear64.Run;
   end Replay;
end Release_Tests;
