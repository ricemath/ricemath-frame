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
      Source : constant Table := Load;
      type Operation is
        (Local_Load,
         Projected_Load,
         Released_Local_Stiffness,
         Released_Fixed_End,
         Timoshenko_Local_Stiffness,
         Timoshenko_Global_Stiffness,
         Spring_Local_Stiffness,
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
         A         : array (0 .. 11) of Real := [others => 0.0];
         Separator : constant String :=
           (if Ada.Strings.Fixed.Index (Text, ",") > 0 then "," else " ");
         First     : Positive := Text'First;
         Last      : Natural;
         Entry_No  : Natural;
         function Pick (R : F.El.Matrix_6_Results.Result) return Scalar.Result
         is (if R.Kind /= Success
             then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No / 6, Entry_No mod 6)));
         function Pick (R : P.Results.Result) return Scalar.Result
         is (if R.Kind /= Success
             then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No)));
         function Pick (R : F.Results.Result) return Scalar.Result
         is (if R.Kind /= Success
             then Failure (R.Fault)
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
              when Local_Load                  =>
                Pick
                  (P.Local_Load
                     (A (1), A (2), [A (3), A (4)], [A (5), A (6)])),
              when Projected_Load              =>
                Pick
                  (P.Projected_Load (A (1), [A (2), A (3)], [A (4), A (5)])),
              when Released_Local_Stiffness    =>
                Pick
                  (F.Released_Local_Stiffness
                     (A (1),
                      A (2),
                      A (3),
                      A (4),
                      N.Release'Val (Integer (A (5))))),
              when Released_Fixed_End          =>
                Pick
                  (F.Released_Fixed_End
                     (A (1),
                      [A (3), A (4), A (5), A (6), A (7), A (8)],
                      N.Release'Val (Integer (A (2))))),
              when Timoshenko_Local_Stiffness  =>
                Pick
                  (F.Timoshenko_Local_Stiffness
                     (A (1), A (2), A (3), A (4), A (5), A (6))),
              when Timoshenko_Global_Stiffness =>
                Pick
                  (F.Timoshenko_Global_Stiffness
                     (A (1),
                      A (2),
                      A (3),
                      A (4),
                      A (5),
                      [A (6), A (7)],
                      [A (8), A (9)])),
              when Spring_Local_Stiffness      =>
                Pick
                  (F.Spring_Local_Stiffness
                     (A (1), A (2), A (3), A (4), A (5), A (6))),
              when Spring_Fixed_End            =>
                Pick
                  (F.Spring_Fixed_End
                     (A (1),
                      A (2),
                      A (3),
                      A (4),
                      A (5),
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
            Assert (Counts = [0, 0, 0, 0, 0, 0, 48, 12], "spring rows");
         elsif Ada.Strings.Fixed.Index (Path, "timoshenko") > 0 then
            Assert (Counts = [0, 0, 0, 0, 216, 638, 0, 0], "shear rows");
         else
            Assert (Counts = [9, 11, 578, 122, 0, 0, 0, 0], "rows");
         end if;
      end Run;
   end Replay_Cases;
   procedure Properties (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package F is new Ricemath_Frame.Releases (Long_Float, Float64);
      package P is new Ricemath_Frame.Projection (Long_Float, Float64);
      use Float64;
      type Lengths is array (Positive range <>) of Long_Float;
      Ls        : constant Lengths := [0.75, 3.0, 1.0E13];
      V         : constant Vector_6 := [7.0, -11.0, 13.0, -17.0, 19.0, -23.0];
      procedure Close (A, B, Scale : Long_Float);
      procedure Close (A, B, Scale : Long_Float) is
      begin
         Assert
           (abs (A - B)
            <= 8.0
               * (Long_Float'Adjacent (abs Scale, Long_Float'Last)
                  - abs Scale),
            "property tolerance");
      end Close;
      procedure Matrices (L : Long_Float; Ends : Float64.Release);
      procedure Matrices (L : Long_Float; Ends : Float64.Release) is
         K     : constant F.El.Matrix_6 :=
           F.Released_Local_Stiffness (2.0E8, 0.004, 8.0E-5, L, Ends).Value;
         Raw   : constant F.El.Matrix_6 :=
           F.El.Frame_Local_Stiffness (2.0E8, 0.004, 8.0E-5, L).Value;
         Out_F : constant Vector_6 := F.Released_Fixed_End (L, V, Ends).Value;
      begin
         for R in 0 .. 5 loop
            for C in 0 .. 5 loop
               if Ends = Neither then
                  Assert
                    (Replay_Rules.Same_Bits (K (R, C), Raw (R, C)),
                     "unreleased bits");
               end if;
               if ((Ends in Start | Both) and (R = 2 or C = 2))
                 or ((Ends in End_Release | Both) and (R = 5 or C = 5))
               then
                  Assert
                    (Replay_Rules.Same_Bits (K (R, C), 0.0), "released zero");
               end if;
               Close
                 (K (R, C),
                  K (C, R),
                  Long_Float'Max (abs K (R, C), abs K (C, R)));
            end loop;
         end loop;
         Close
           (Out_F (1) + Out_F (4),
            V (1) + V (4),
            Long_Float'Max (abs Out_F (1), abs Out_F (4)));
         Close
           (Out_F (2) + Out_F (5) + L * Out_F (4),
            V (2) + V (5) + L * V (4),
            Long_Float'Max (23.0, abs (L * V (4))));
         Assert (Out_F (0) = V (0) and Out_F (3) = V (3), "axial unchanged");
         if Ends in Start | Both then
            Assert (Replay_Rules.Same_Bits (Out_F (2), 0.0), "start moment");
         end if;
         if Ends in End_Release | Both then
            Assert (Replay_Rules.Same_Bits (Out_F (5), 0.0), "end moment");
         end if;
      end Matrices;
      Ends_List : constant Node_Array :=
        [[3.0, 4.0], [-3.0, 4.0], [0.0, -5.0], [5.0, 0.0], [1.0E20, 1.0E20]];
      Loads     : constant Node_Array :=
        [[3.0, -7.0], [0.0, 0.0], [-11.0, 2.0]];
   begin
      for L of Ls loop
         for Ends in Float64.Release loop
            Matrices (L, Ends);
         end loop;
      end loop;
      for Finish of Ends_List loop
         for Q of Loads loop
            declare
               W    : constant Vector_2 :=
                 P.Local_Load (Q (0), Q (1), [0.0, 0.0], Finish).Value;
               Norm : constant Long_Float := F.El.Helpers.Hypot (Q (0), Q (1));
            begin
               Close (F.El.Helpers.Hypot (W (0), W (1)), Norm, Norm);
            end;
         end loop;
      end loop;
      for X of Lengths'([-3.0, 3.0]) loop
         for Y of Lengths'([-4.0, 4.0]) loop
            declare
               W : constant Vector_2 :=
                 P.Projected_Load (-10.0, [0.0, 0.0], [X, Y]).Value;
            begin
               Close ((Y / 5.0 * W (0) + X / 5.0 * W (1)) * 5.0, -30.0, 30.0);
               Assert
                 (abs (X / 5.0 * W (0) - Y / 5.0 * W (1)) <= 80.0 * Epsilon,
                  "vertical direction");
            end;
         end loop;
      end loop;
      for Y of Lengths'([-5.0, 5.0]) loop
         for W of P.Projected_Load (-10.0, [0.0, 0.0], [0.0, Y]).Value loop
            Assert (W = 0.0, "vertical member");
         end loop;
      end loop;
   end Properties;
   procedure Limits (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package F is new Ricemath_Frame.Releases (Long_Float, Float64);
      package P is new Ricemath_Frame.Projection (Long_Float, Float64);
      use Float64;
      Nan    : constant Long_Float := To_Float ("nan");
      V      : constant Vector_6 := [-0.0, 2.5, -7.0, 3.0, -11.0, 13.0];
      Raw    : constant F.El.Matrix_6 :=
        F.El.Frame_Local_Stiffness (200.0, 2.0, 3.0, 4.0).Value;
      Rigid  : constant F.El.Matrix_6 :=
        F.Timoshenko_Local_Stiffness (200.0, 1.0E30, 2.0, 1.5, 3.0, 4.0).Value;
      Hinge  : constant F.El.Matrix_6 :=
        F.Released_Local_Stiffness (8.0, 2.0, 1.0, 4.0, Both).Value;
      Spring : constant F.El.Matrix_6 :=
        F.Spring_Local_Stiffness (8.0, 2.0, 1.0, 4.0, 0.0, 0.0).Value;
      Load   : constant Vector_6 :=
        F.Spring_Fixed_End (8.0, 1.0, 4.0, 0.0, 0.0, V).Value;
      Target : constant Vector_6 := F.Released_Fixed_End (4.0, V, Both).Value;
   begin
      Assert
        (P.Local_Load (Nan, Nan, [Nan, Nan], [Nan, Nan]).Fault.Name = "qx",
         "load check order");
      Assert
        (P.Local_Load (1.0, Nan, [Nan, Nan], [Nan, Nan]).Fault.Name = "qy",
         "load check order");
      Assert
        (P.Projected_Load (Nan, [Nan, Nan], [Nan, Nan]).Fault.Name = "qy",
         "projected check order");
      Assert
        (F.Released_Fixed_End (0.0, [others => Nan], Both).Fault.Name = "l",
         "length before vector");
      for J in V'Range loop
         declare
            Bad : Vector_6 := V;
         begin
            Bad (J) := Nan;
            Assert
              (F.Released_Fixed_End (1.0, Bad, Both).Fault.Name = "fef",
               "every vector entry");
         end;
         Assert
           (Replay_Rules.Same_Bits
              (F.Released_Fixed_End (4.0, V, Neither).Value (J), V (J)),
            "unreleased signed zero");
         Assert
           (abs (Load (J) - Target (J)) <= 8.0 * Epsilon * 23.0,
            "spring load hinge limit");
         for K in V'Range loop
            Assert
              (abs (Rigid (J, K) - Raw (J, K)) < 1.0E-10, "shear rigid limit");
            Assert
              (abs (Spring (J, K) - Hinge (J, K)) <= 8.0 * Epsilon,
               "spring hinge limit");
         end loop;
      end loop;
      Assert
        (F.Released_Local_Stiffness (1.0E300, 1.0E10, 1.0, 1.0, Neither).Kind
         = No_Value,
         "overflow");
      Assert
        (F.Released_Fixed_End (0.25, [others => Long_Float'Last], Start).Kind
         = No_Value,
         "overflow");
   end Limits;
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
