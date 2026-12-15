with Ada.Text_IO;
with Ada.Characters.Handling;
with Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Replay_Rules;
with Ricemath_Frame.Element;
with Ricemath_Frame.Fixed_End;
with Ricemath_Frame.Releases;
with Ricemath_Frame.Projection;
with Ricemath_Frame.Thermal;
with Ricemath_Frame.Varying;
with Ricemath_Frame.Diagram;

package body Element_Tests is
   use Ricemath_Frame;
   type Long_Float_Array is array (Positive range <>) of Long_Float;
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
         if Ada.Strings.Fixed.Index (Path, "diagram_") = 0 then
            Text := To_Unbounded_String (Header);
         end if;
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : Unbounded_String :=
                 To_Unbounded_String (Ada.Text_IO.Get_Line (File));
               Pos  : Natural := Index (Line, "\t");
            begin
               while Pos > 0 loop
                  Replace_Slice (Line, Pos, Pos + 1, [ASCII.HT]);
                  Pos := Index (Line, "\t");
               end loop;
               Append (Text, Line & ASCII.LF);
            end;
         end loop;
         Ada.Text_IO.Close (File);
         return Parse (To_String (Text), Path);
      end Load;
      package F is new Ricemath_Frame.Fixed_End (Real, N);
      package Rel is new Ricemath_Frame.Releases (Real, N);
      package E renames Rel.El;
      package P is new Ricemath_Frame.Projection (Real, N);
      package Th is new Ricemath_Frame.Thermal (Real, N);
      package Vr is new Ricemath_Frame.Varying (Real, N);
      package Dg is new Ricemath_Frame.Diagram (Real, N);
      package Scalar is new Value_Results (Real);
      Source        : constant Table := Load;
      Ys, Bounds    : array (1 .. Row_Count (Source)) of Long_Float :=
        [others => 0.0];
      type Operation is
        (Frame_Local_Stiffness,
         Frame_Global_Stiffness,
         Truss_Global_Stiffness,
         Fef_Uniform,
         Fef_Partial_Uniform,
         Fef_Point,
         Fef_Couple,
         Frame_Local_Geometric_Stiffness,
         Frame_Global_Geometric_Stiffness,
         Local_Load,
         Projected_Load,
         Released_Local_Stiffness,
         Released_Fixed_End,
         Timoshenko_Local_Stiffness,
         Timoshenko_Global_Stiffness,
         Spring_Local_Stiffness,
         Spring_Fixed_End,
         Fef_Thermal,
         Fef_Linear,
         Fef_Axial_Uniform,
         Fef_Axial_Point,
         Section_Forces,
         Section_Deflection,
         Section_Forces_Point,
         Section_Forces_Linear,
         Section_Forces_Couple,
         Section_Deflection_Point,
         Section_Deflection_Couple,
         Section_Deflection_Linear);
      type Count_Array is array (Operation) of Natural;
      Counts        : Count_Array := [others => 0];
      Expected_Rows : constant Count_Array :=
        (if Real'Machine_Mantissa = 24
         then
           [331,
            401,
            132,
            27,
            39,
            44,
            31,
            0,
            0,
            9,
            11,
            578,
            122,
            0,
            0,
            0,
            0,
            26,
            38,
            19,
            43,
            63,
            38,
            0,
            0,
            0,
            0,
            0,
            0]
         else
           [366,
            436,
            132,
            32,
            39,
            44,
            31,
            0,
            0,
            9,
            11,
            578,
            122,
            0,
            0,
            0,
            0,
            26,
            38,
            19,
            43,
            63,
            38,
            0,
            0,
            0,
            0,
            0,
            0]);
      function Name (Kind : Operation) return String
      is (Ada.Characters.Handling.To_Lower (Kind'Image));
      function Failure (F : Error) return Scalar.Result
      is (if F.Kind = Invalid_Input
          then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
          else (No_Value, 0, F.Reason_Length, F));
      Entry_No      : Natural;
      function Pick (R : E.Matrix_6_Results.Result) return Scalar.Result
      is (if R.Kind /= Success
          then Failure (R.Fault)
          else (Success, 0, 0, R.Value (Entry_No / 6, Entry_No mod 6)));
      function Release_Value
        (Kind : Operation; A : N.Real_Array) return Scalar.Result;
      function Release_Value
        (Kind : Operation; A : N.Real_Array) return Scalar.Result
      is
         function Pick (R : Th.Results.Result) return Scalar.Result
         is (if R.Kind /= Success
             then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No)));
         function Pick (R : P.Results.Result) return Scalar.Result
         is (if R.Kind /= Success
             then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No)));
         function Pick (R : Rel.Results.Result) return Scalar.Result
         is (if R.Kind /= Success
             then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No)));
         function Pick (R : Vr.Results.Result) return Scalar.Result
         is (if R.Kind /= Success
             then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No)));
         function Pick (R : Dg.Forces_Results.Result) return Scalar.Result
         is (if R.Kind /= Success
             then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No)));
         function Pick (R : Dg.Deflection_Results.Result) return Scalar.Result
         is (if R.Kind /= Success
             then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No)));
         function Six (First : Natural) return N.Vector_6
         is ([A (First),
              A (First + 1),
              A (First + 2),
              A (First + 3),
              A (First + 4),
              A (First + 5)]);
      begin
         return
           (case Kind is
              when Section_Forces_Point        =>
                Pick
                  (Dg.Section_Forces_Point
                     (Six (1), A (7), A (8), A (9), A (10))),
              when Section_Forces_Linear       =>
                Pick
                  (Dg.Section_Forces_Linear
                     (Six (1), A (7), A (8), A (9), A (10), A (11), A (12))),
              when Section_Forces_Couple       =>
                Pick
                  (Dg.Section_Forces_Couple
                     (Six (1), A (7), A (8), A (9), A (10))),
              when Section_Deflection_Point    =>
                Pick
                  (Dg.Section_Deflection_Point
                     (Six (1), A (7), A (8), A (9), A (10), A (11), A (12))),
              when Section_Deflection_Couple   =>
                Pick
                  (Dg.Section_Deflection_Couple
                     (Six (1), A (7), A (8), A (9), A (10), A (11), A (12))),
              when Section_Deflection_Linear   =>
                Pick
                  (Dg.Section_Deflection_Linear
                     (Six (1),
                      A (7),
                      A (8),
                      (A (9), A (10), A (11), A (12)),
                      A (13),
                      A (14))),
              when Fef_Linear                  =>
                Pick (Vr.Fef_Linear (A (1), A (2), A (3), A (4), A (5))),
              when Fef_Axial_Uniform           =>
                Pick (Vr.Fef_Axial_Uniform (A (1), A (2))),
              when Fef_Axial_Point             =>
                Pick (Vr.Fef_Axial_Point (A (1), A (2), A (3))),
              when Section_Forces              =>
                Pick
                  (Dg.Section_Forces (Six (1), A (7), A (8), A (9), A (10))),
              when Section_Deflection          =>
                Pick
                  (Dg.Section_Deflection
                     (Six (1), A (7), A (8), A (9), A (10), A (11))),
              when Fef_Thermal                 =>
                Pick
                  (Th.Fef_Thermal
                     (A (1), A (2), A (3), A (4), A (5), A (6), A (7))),
              when Local_Load                  =>
                Pick
                  (P.Local_Load
                     (A (1), A (2), [A (3), A (4)], [A (5), A (6)])),
              when Projected_Load              =>
                Pick
                  (P.Projected_Load (A (1), [A (2), A (3)], [A (4), A (5)])),
              when Released_Local_Stiffness    =>
                Pick
                  (Rel.Released_Local_Stiffness
                     (A (1),
                      A (2),
                      A (3),
                      A (4),
                      N.Release'Val (Integer (A (5))))),
              when Released_Fixed_End          =>
                Pick
                  (Rel.Released_Fixed_End
                     (A (1),
                      [A (3), A (4), A (5), A (6), A (7), A (8)],
                      N.Release'Val (Integer (A (2))))),
              when Timoshenko_Local_Stiffness  =>
                Pick
                  (Rel.Timoshenko_Local_Stiffness
                     (A (1), A (2), A (3), A (4), A (5), A (6))),
              when Timoshenko_Global_Stiffness =>
                Pick
                  (Rel.Timoshenko_Global_Stiffness
                     (A (1),
                      A (2),
                      A (3),
                      A (4),
                      A (5),
                      [A (6), A (7)],
                      [A (8), A (9)])),
              when Spring_Local_Stiffness      =>
                Pick
                  (Rel.Spring_Local_Stiffness
                     (A (1), A (2), A (3), A (4), A (5), A (6))),
              when Spring_Fixed_End            =>
                Pick
                  (Rel.Spring_Fixed_End
                     (A (1),
                      A (2),
                      A (3),
                      A (4),
                      A (5),
                      [A (6), A (7), A (8), A (9), A (10), A (11)])),
              when others                      => raise Program_Error);
      end Release_Value;
      function Evaluate (Kind : Operation; Text : String) return Scalar.Result;
      function Evaluate (Kind : Operation; Text : String) return Scalar.Result
      is
         A         : N.Real_Array (0 .. 14) := [others => 0.0];
         Separator : constant String :=
           (if Ada.Strings.Fixed.Index (Text, ",") > 0 then "," else " ");
         First     : Positive := Text'First;
         Last      : Natural;
         function Pick (R : E.Matrix_4_Results.Result) return Scalar.Result
         is (if R.Kind /= Success
             then Failure (R.Fault)
             else (Success, 0, 0, R.Value (Entry_No / 4, Entry_No mod 4)));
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
              when Frame_Local_Stiffness            =>
                Pick (E.Frame_Local_Stiffness (A (1), A (2), A (3), A (4))),
              when Frame_Global_Stiffness           =>
                Pick
                  (E.Frame_Global_Stiffness
                     (A (1), A (2), A (3), [A (4), A (5)], [A (6), A (7)])),
              when Truss_Global_Stiffness           =>
                Pick
                  (E.Truss_Global_Stiffness
                     (A (1), A (2), [A (3), A (4)], [A (5), A (6)])),
              when Fef_Uniform                      =>
                Pick (F.Fef_Uniform (A (1), A (2))),
              when Fef_Partial_Uniform              =>
                Pick (F.Fef_Partial_Uniform (A (1), A (2), A (3), A (4))),
              when Fef_Point                        =>
                Pick (F.Fef_Point (A (1), A (2), A (3))),
              when Fef_Couple                       =>
                Pick (F.Fef_Couple (A (1), A (2), A (3))),
              when Frame_Local_Geometric_Stiffness  =>
                Pick (E.Frame_Local_Geometric_Stiffness (A (1), A (2))),
              when Frame_Global_Geometric_Stiffness =>
                Pick
                  (E.Frame_Global_Geometric_Stiffness
                     (A (1), [A (2), A (3)], [A (4), A (5)])),
              when others                           =>
                Release_Value (Kind, A));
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
         if Counts (Frame_Local_Geometric_Stiffness) > 0 then
            Assert
              (Counts (Frame_Local_Geometric_Stiffness)
               + Counts (Frame_Global_Geometric_Stiffness)
               = 45,
               "geometric rows");
            return;
         end if;
         if Ada.Strings.Fixed.Index (Path, "diagram_") > 0 then
            declare
               Total : Natural := 0;
            begin
               for Count of Counts loop
                  Total := Total + Count;
               end loop;
               Assert
                 (Total = Row_Count (Source) and Total > 60,
                  "every diagram row replayed");
            end;
         elsif Ada.Strings.Fixed.Index (Path, "semi_rigid") > 0 then
            Assert
              (Counts (Spring_Local_Stiffness) = 48
               and Counts (Spring_Fixed_End) = 12,
               "spring rows");
         elsif Ada.Strings.Fixed.Index (Path, "timoshenko") > 0 then
            Assert
              (Counts (Timoshenko_Local_Stiffness) = 216
               and Counts (Timoshenko_Global_Stiffness) = 638,
               "shear rows");
         else
            Assert (Counts = Expected_Rows, "fixture counts");
         end if;
      end Run;
   end Replay_Cases;
   procedure Replay (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package Single is new
        Replay_Cases (Float, Float32, "tests/fixtures/values_f32.tsv");
      package Double is new
        Replay_Cases (Long_Float, Float64, "tests/fixtures/values.tsv");
      package Geo32 is new
        Replay_Cases (Float, Float32, "tests/data/geometric_f32.tsv");
      package Geo64 is new
        Replay_Cases (Long_Float, Float64, "tests/data/geometric.tsv");
      package Spring32 is new
        Replay_Cases (Float, Float32, "tests/data/semi_rigid_f32.tsv");
      package Spring64 is new
        Replay_Cases (Long_Float, Float64, "tests/data/semi_rigid.tsv");
      package Shear32 is new
        Replay_Cases (Float, Float32, "tests/data/timoshenko_f32.tsv");
      package Shear64 is new
        Replay_Cases (Long_Float, Float64, "tests/data/timoshenko.tsv");
      package Loads32 is new
        Replay_Cases (Float, Float32, "tests/data/diagram_loads_f32.tsv");
      package Loads64 is new
        Replay_Cases (Long_Float, Float64, "tests/data/diagram_loads.tsv");
      package Deflect32 is new
        Replay_Cases (Float, Float32, "tests/data/diagram_deflection_f32.tsv");
      package Deflect64 is new
        Replay_Cases
          (Long_Float,
           Float64,
           "tests/data/diagram_deflection.tsv");
   begin
      Loads32.Run;
      Loads64.Run;
      Deflect32.Run;
      Deflect64.Run;
      Spring32.Run;
      Spring64.Run;
      Shear32.Run;
      Shear64.Run;
      Single.Run;
      Double.Run;
      Geo32.Run;
      Geo64.Run;
   end Replay;
   procedure Properties (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package E is new Ricemath_Frame.Element (Long_Float, Float64);
      package S is new Ricemath_Frame.Element (Float, Float32);
      K          : constant E.Matrix_6 :=
        E.Frame_Global_Stiffness
          (2.0E8, 4.0E-3, 8.0E-5, [0.0, 0.0], [3.0, 4.0])
          .Value;
      A          : constant E.Matrix_6 :=
        E.Frame_Local_Stiffness (2.0E8, 4.0E-3, 8.0E-5, 4.0).Value;
      B          : constant E.Matrix_6 :=
        E.Frame_Local_Stiffness (2.0E8, 4.0E-3, 8.0E-5, 8.0).Value;
      Horizontal : constant E.Matrix_6 :=
        E.Frame_Global_Stiffness
          (2.0E8, 4.0E-3, 8.0E-5, [5.0, 1.0], [9.0, 1.0])
          .Value;
      T          : constant S.Matrix_4 :=
        S.Truss_Global_Stiffness (70.0E9, 1.5E-3, [0.0, 0.0], [3.0, 4.0])
          .Value;
   begin
      for R in 0 .. 5 loop
         for C in 0 .. 5 loop
            Assert (Replay_Rules.Same_Bits (K (R, C), K (C, R)), "symmetry");
            Assert (A (R, C) = Horizontal (R, C), "horizontal axes");
         end loop;
         Assert
           (abs (K (R, 0) + K (R, 1) + K (R, 3) + K (R, 4)) < 1.0E-4,
            "translation");
         Assert
           (abs (K (R, 2) - 4.0 * K (R, 3) + 3.0 * K (R, 4) + K (R, 5))
            < 1.0E-4,
            "rotation");
      end loop;
      for R in 0 .. 3 loop
         Assert
           (abs (T (R, 0) + T (R, 2)) <= 1.0E-6 * T (0, 0),
            "truss translation");
      end loop;
      Assert
        (A (0, 0) = 2.0 * B (0, 0)
         and A (1, 1) = 8.0 * B (1, 1)
         and A (1, 2) = 4.0 * B (1, 2)
         and A (2, 2) = 2.0 * B (2, 2),
         "length scaling");
   end Properties;
   function Ulp (X : Long_Float) return Long_Float
   is (Long_Float'Adjacent (abs X, Long_Float'Last) - abs X);
   procedure Balance (V : Float64.Vector_6; L, Load, Moment : Long_Float);
   procedure Balance (V : Float64.Vector_6; L, Load, Moment : Long_Float) is
      Force_Scale  : constant Long_Float :=
        Long_Float'Max (abs V (1), Long_Float'Max (abs V (4), abs Load));
      Moment_Scale : constant Long_Float :=
        Long_Float'Max
          (Long_Float'Max (abs V (2), abs V (5)),
           Long_Float'Max (abs (L * V (4)), abs Moment));
   begin
      Assert
        (Replay_Rules.Same_Bits (V (0), 0.0)
         and Replay_Rules.Same_Bits (V (3), 0.0),
         "axial zero bits");
      Assert
        (abs (V (1) + V (4) + Load) <= 16.0 * Ulp (Force_Scale),
         "force balance");
      Assert
        (abs (V (2) + V (5) + L * V (4) + Moment) <= 16.0 * Ulp (Moment_Scale),
         "moment balance");
   end Balance;
   procedure Loads (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package F is new Ricemath_Frame.Fixed_End (Long_Float, Float64);
      Cases : constant array (1 .. 3, 1 .. 4) of Long_Float :=
        [[3.0, 0.2, 1.7, 2.0], [-7.0, 2.0, 5.0, 8.0], [0.25, 0.0, 0.5, 0.5]];
   begin
      for J in Cases'Range (1) loop
         declare
            W     : constant Long_Float := Cases (J, 1);
            A     : constant Long_Float := Cases (J, 2);
            B     : constant Long_Float := Cases (J, 3);
            L     : constant Long_Float := Cases (J, 4);
            Total : constant Long_Float := W * (B - A);
            U     : constant Float64.Vector_6 := F.Fef_Uniform (W, L).Value;
            P     : constant Float64.Vector_6 :=
              F.Fef_Partial_Uniform (W, 0.0, L, L).Value;
            Left  : constant Float64.Vector_6 :=
              F.Fef_Partial_Uniform (W, 0.0, L / 2.0, L).Value;
            Right : constant Float64.Vector_6 :=
              F.Fef_Partial_Uniform (W, L / 2.0, L, L).Value;
         begin
            Balance (U, L, W * L, W * L * L / 2.0);
            Balance
              (F.Fef_Partial_Uniform (W, A, B, L).Value,
               L,
               Total,
               Total * (A + B) / 2.0);
            Balance (F.Fef_Point (W, A, L).Value, L, W, W * A);
            Balance (F.Fef_Couple (W, A, L).Value, L, 0.0, W);
            for R in U'Range loop
               Assert (abs (P (R) - U (R)) <= 8.0 * Ulp (U (R)), "cover");
               Assert
                 (abs (Left (R) + Right (R) - U (R)) <= 8.0 * Ulp (U (R)),
                  "split");
               Assert
                 (F.Fef_Point (W, 0.0, L).Value (R)
                  = (if R = 1 then -W else 0.0),
                  "start load");
               Assert
                 (F.Fef_Point (W, L, L).Value (R)
                  = (if R = 4 then -W else 0.0),
                  "end load");
            end loop;
         end;
      end loop;
   end Loads;
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
   procedure Geometric_Properties;
   procedure Geometric_Properties is
      package E is new Ricemath_Frame.Element (Real, N);
      Forces : constant array (1 .. 2) of Real := [-1000.0, 25000.0];
      function Matrix (Force : Real; Rotated : Boolean) return E.Matrix_6
      is (if Rotated
          then
            E.Frame_Global_Geometric_Stiffness (Force, [1.0, 2.0], [-2.0, 6.0])
              .Value
          else E.Frame_Local_Geometric_Stiffness (Force, 5.0).Value);
   begin
      for Rotated in Boolean loop
         for Force of Forces loop
            declare
               K      : constant E.Matrix_6 := Matrix (Force, Rotated);
               Double : constant E.Matrix_6 := Matrix (2.0 * Force, Rotated);
               Zero   : constant E.Matrix_6 := Matrix (0.0, Rotated);
            begin
               for R in 0 .. 5 loop
                  for C in 0 .. 5 loop
                     Assert
                       (Replay_Rules.Same_Bits
                          (Long_Float (K (R, C)), Long_Float (K (C, R))),
                        "geometric symmetry");
                     Assert
                       (Replay_Rules.Same_Bits
                          (Long_Float (Double (R, C)),
                           Long_Float (2.0 * K (R, C))),
                        "force scaling");
                     Assert (abs Zero (R, C) = 0.0, "zero force");
                  end loop;
                  for C in 0 .. 1 loop
                     Assert
                       (abs (K (R, C) + K (R, C + 3))
                        <= 4.0 * N.Epsilon * (abs K (R, C) + abs K (R, C + 3)),
                        "geometric translation");
                  end loop;
               end loop;
            end;
         end loop;
      end loop;
   end Geometric_Properties;
   procedure Geometry (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      procedure Single is new Geometric_Properties (Float, Float32);
      procedure Double is new Geometric_Properties (Long_Float, Float64);
      package E is new Ricemath_Frame.Element (Float, Float32);
      Lengths : constant array (1 .. 2) of Float := [1.0E-20, 1.0E20];
      use type E.Matrix_6;
   begin
      Single;
      Double;
      for L of Lengths loop
         Assert
           (E.Frame_Local_Geometric_Stiffness (1.0E-10, L).Value
            = E.Frame_Global_Geometric_Stiffness
                (1.0E-10, [0.0, 0.0], [L, 0.0])
                .Value,
            "extreme length");
      end loop;
      Assert
        (E.Frame_Local_Geometric_Stiffness (Float'Last, 0.01).Kind = No_Value,
         "geometric overflow");
   end Geometry;
   package E64 is new Ricemath_Frame.Element (Long_Float, Float64);
   package E32 is new Ricemath_Frame.Element (Float, Float32);
   package F64 is new Ricemath_Frame.Fixed_End (Long_Float, Float64);
   procedure Check (Fault : Error; Name, Reason : String);
   procedure Check (Fault : Error; Name, Reason : String) is
   begin
      Assert (Fault.Kind = Invalid_Input, "invalid input kind");
      Assert
        (Display (Fault) = "invalid input " & Name & ": " & Reason,
         "ordered error text");
   end Check;
   procedure Positive_Error (Fault : Error; Name : String);
   procedure Positive_Error (Fault : Error; Name : String) is
   begin
      Check (Fault, Name, "must be finite and greater than 0");
   end Positive_Error;
   procedure Element_Errors;
   procedure Element_Errors is
      package E renames E64;
      package S renames E32;
      Nan : constant Long_Float := To_Float ("nan");
      Inf : constant Long_Float := To_Float ("inf");
   begin
      Positive_Error (E.Frame_Local_Stiffness (0.0, 0.0, 0.0, 0.0).Fault, "e");
      Positive_Error
        (E.Frame_Local_Stiffness (1.0, Nan, -1.0, 0.0).Fault, "a");
      Positive_Error
        (E.Frame_Local_Stiffness (1.0, 1.0, -1.0, 0.0).Fault, "i");
      Positive_Error (E.Frame_Local_Stiffness (1.0, 1.0, 1.0, 0.0).Fault, "l");
      Check
        (E.Frame_Global_Stiffness (1.0, 1.0, 1.0, [Inf, 0.0], [Nan, 0.0])
           .Fault,
         "start",
         "must be finite");
      Check
        (E.Frame_Global_Stiffness (1.0, 1.0, 1.0, [0.0, 0.0], [Inf, 0.0])
           .Fault,
         "end",
         "must be finite");
      Check
        (E.Frame_Global_Stiffness (1.0, 1.0, 1.0, [1.0, 1.0], [1.0, 1.0])
           .Fault,
         "end",
         "must differ from start");
      Assert
        (E.Frame_Local_Stiffness (1.0E300, 1.0, 1.0, 1.0E-10).Kind = No_Value,
         "local overflow");
      Assert
        (S.Frame_Global_Stiffness
           (1.0E38, 1.0E10, 1.0, [0.0, 0.0], [1.0E-10, 0.0])
           .Kind
         = No_Value,
         "global overflow");
      Assert
        (E.Truss_Global_Stiffness (1.0E300, 1.0E10, [0.0, 0.0], [1.0E-10, 0.0])
           .Kind
         = No_Value,
         "truss overflow");
   end Element_Errors;
   procedure Load_Errors;
   procedure Load_Errors is
      package F renames F64;
      Nan : constant Long_Float := To_Float ("nan");
      Inf : constant Long_Float := To_Float ("inf");
      procedure Position (Fault : Error);
      procedure Position (Fault : Error) is
      begin
         Check (Fault, "a", "must be finite and between 0 and l");
      end Position;
   begin
      for A of Long_Float_Array'([-1.0, Nan, Inf, 3.0]) loop
         Position (F.Fef_Point (1.0, A, 2.0).Fault);
         Position (F.Fef_Couple (1.0, A, 2.0).Fault);
         Position (F.Fef_Partial_Uniform (1.0, A, 1.0, 2.0).Fault);
      end loop;
      for B of Long_Float_Array'([0.0, 1.0, 3.0, Nan]) loop
         Check
           (F.Fef_Partial_Uniform (1.0, 1.0, B, 2.0).Fault,
            "b",
            "must be finite with a < b <= l");
      end loop;
      Check (F.Fef_Uniform (Nan, 0.0).Fault, "w", "must be finite");
      Check
        (F.Fef_Partial_Uniform (Inf, -1.0, 0.0, 0.0).Fault,
         "w",
         "must be finite");
      Check (F.Fef_Point (Inf, -1.0, 0.0).Fault, "p", "must be finite");
      Check (F.Fef_Couple (Nan, -1.0, 0.0).Fault, "m", "must be finite");
      Positive_Error (F.Fef_Uniform (1.0, 0.0).Fault, "l");
      Positive_Error (F.Fef_Point (1.0, Nan, 0.0).Fault, "l");
      Positive_Error (F.Fef_Couple (1.0, -1.0, 0.0).Fault, "l");
      Positive_Error (F.Fef_Partial_Uniform (1.0, -1.0, 0.0, 0.0).Fault, "l");
   end Load_Errors;
   procedure Errors (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
   begin
      Element_Errors;
      Load_Errors;
   end Errors;
end Element_Tests;
