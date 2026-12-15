with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Ricemath_Frame;   use Ricemath_Frame;
with Ricemath_Frame.Model;
with Ricemath_Frame.Linalg;

package body Model_Tests is
   generic
      type Real is digits <>;
   procedure Check_All;
   procedure Check_All is
      package N is new Numerics (Real);
      use N;
      package M is new Ricemath_Frame.Model (Real, N);
      package L is new Ricemath_Frame.Linalg (Real, N);
      function Decode (Text : String; Framed : Boolean) return Error;
      function Decode (Text : String; Framed : Boolean) return Error is
         package R is new Numerics (Real);
         package RM is new Ricemath_Frame.Model (Real, R);
         use R;
         Data : constant Table :=
           Parse
             ("v"
              & ASCII.LF
              & Ada.Strings.Fixed.Translate
                  (Text, Ada.Strings.Maps.To_Mapping (",", ASCII.LF & "")),
              "m");
         function V (J : Positive) return Real
         is (Real (To_Float (Field (Data, J, 1))));
         function I (J : Positive) return Natural
         is (Natural (V (J)));
         Nn   : constant Natural := I (3);
         Ne   : constant Natural := I (4);
         Ns   : constant Natural := I (5);
         Nl   : constant Natural := I (6);
         Nm   : constant Natural := (if Framed then I (7) else 0);
         C    : constant Positive := (if Framed then 3 else 2);
         P    : constant Positive := (if Framed then 8 else 7);
         Eb   : constant Positive := P + 2 * Nn;
         Sb   : constant Positive := Eb + (if Framed then 6 else 4) * Ne;
         Ld   : constant Positive := Sb + (1 + 2 * C) * Ns;
         Ml   : constant Positive := Ld + (1 + C) * Nl;
         function E (J : Positive) return Positive
         is (Eb + (J - 1) * (if Framed then 6 else 4));
         function S (J : Positive) return Positive
         is (Sb + (J - 1) * (1 + 2 * C));
         function L (J : Positive) return Positive
         is (Ld + (J - 1) * (1 + C));
         Ps   : aliased Node_Array :=
           [for J in 1 .. Nn => [V (P + 2 * J - 2), V (P + 2 * J - 1)]];
         Bs   : aliased Bar_Array :=
           [for J in 1 .. Ne =>
              (I (E (J)), I (E (J) + 1), V (E (J) + 2), V (E (J) + 3))];
         Ms   : aliased Member_Array :=
           [for J in 1 .. (if Framed then Ne else 0) =>
              (I (E (J)),
               I (E (J) + 1),
               V (E (J) + 2),
               V (E (J) + 3),
               V (E (J) + 4),
               Release'Val (I (E (J) + 5)))];
         Ss   : aliased Support_Array :=
           [for J in 1 .. Ns =>
              (I (S (J)),
               [for K in 0 .. 2 => K < C and then V (S (J) + 1 + K) /= 0.0],
               [for K in 0 .. 2 =>
                  (if K < C then V (S (J) + 1 + C + K) else 0.0)])];
         Ls   : aliased Nodal_Load_Array :=
           [for J in 1 .. Nl =>
              (I (L (J)),
               [for K in 0 .. 2 =>
                  (if K < C then V (L (J) + 1 + K) else 0.0)])];
         Mls  : aliased Member_Load_Array :=
           [for J in 1 .. Nm =>
              (I (Ml + 7 * J - 7),
               [for K in 0 .. 5 => V (Ml + 7 * J - 6 + K)])];
      begin
         Assert (Row_Count (Data) = Ml - 1 + 7 * Nm, "decoded all fields");
         if Framed then
            return
              RM.Check
                (Frame'
                   (Ps'Access, Ms'Access, Ss'Access, Ls'Access, Mls'Access));
         end if;
         return RM.Check (Truss'(Ps'Access, Bs'Access, Ss'Access, Ls'Access));
      end Decode;
      procedure Expect (F : Error; Name : String := "") is
      begin
         Assert
           ((if Name = ""
             then F.Kind = Success
             else F.Kind = Invalid_Input and then F.Name = Name),
            Display (F));
      end Expect;
      --  Given valid models, When fields change, Then report the first bad slice.
      procedure Model_Checks is
         package R is new Numerics (Real);
         package RM is new Ricemath_Frame.Model (Real, R);
         use R;
         Nan : constant Real := Real (To_Float ("nan"));
         Inf : constant Real := Real (To_Float ("inf"));
         Ps  : aliased Node_Array (7 .. 8);
         Bs  : aliased Bar_Array (3 .. 3);
         Ms  : aliased Member_Array (4 .. 4);
         Ss  : aliased Support_Array (5 .. 5);
         Ls  : aliased Nodal_Load_Array (6 .. 6);
         Fs  : aliased Member_Load_Array (9 .. 9);
         T   : constant Truss := (Ps'Access, Bs'Access, Ss'Access, Ls'Access);
         F   : constant Frame :=
           (Ps'Access, Ms'Access, Ss'Access, Ls'Access, Fs'Access);
         function Name (J : Natural) return String
         is (case J is
               when 1 | 21                  => "nodes",
               when 2 .. 7 | 16 | 20        => "members",
               when 8 .. 11 | 17 .. 18 | 22 => "supports",
               when 12 .. 13 | 19           => "loads",
               when 14 .. 15                => "member_loads",
               when others                  => "");
      begin
         Assert (RM.Dofs (T) = 4 and RM.Dofs (F) = 6, "dofs");
         for J in 0 .. 22 loop
            Ps :=
              [[(if J = 21 then -Inf else 0.0), (if J = 1 then Nan else 0.0)],
               [(if J = 5 then 0.0 else 4.0), 0.0]];
            Ms (4) :=
              ((if J = 2 then 2 else 0),
               (case J is
                  when 1      => 9,
                  when 3      => 2,
                  when 4      => 0,
                  when others => 1),
               (case J is
                  when 6      => Inf,
                  when 20     => 0.0,
                  when others => 2.0),
               (if J = 7 then -1.0 else 3.0),
               (if J = 16 then 0.0 else 4.0),
               Neither);
            Bs (3) := (Ms (4).Start, Ms (4).Finish, Ms (4).E, Ms (4).Area);
            Ss (5) :=
              ((if J = 8 then 2 else 0),
               [J = 11, False, J = 17],
               [(case J is
                   when 9      => -1.0,
                   when 10     => Nan,
                   when 11     => 1.0,
                   when others => 0.0),
                (if J = 22 then Inf else 0.0),
                (if J = 18 then 3.0 else 0.0)]);
            Ls (6) :=
              ((if J in 8 | 12 then 2 else 0),
               [(if J = 13 then Inf else 1.0),
                -2.0,
                (if J = 19 then 1.0 else 0.0)]);
            Fs (9) :=
              ((if J in 12 | 14 then 1 else 0),
               [1 => (if J = 15 then Inf else 0.0), others => 0.0]);
            Expect (RM.Check (F), (if J in 17 .. 19 then "" else Name (J)));
            Expect
              (RM.Check (T),
               (if Name (J) = "members"
                then (if J = 16 then "" else "bars")
                elsif Name (J) = "member_loads"
                then ""
                else Name (J)));
         end loop;
         Expect (Decode ("0,0,0,0,0,0", False));
         Expect (Decode ("0,0,0,0,0,0,0", True));
      end Model_Checks;
      procedure Slice_Checks is
         W     : constant Real_Array (4 .. 46) :=
           [others => Real (To_Float ("nan"))];
         D     : constant Real_Array (3 .. 9) :=
           [others => Real (To_Float ("inf"))];
         Empty : Real_Array (1 .. 0);
      begin
         Expect (M.Check_Slices (0, Empty, Empty, Empty));
         Expect (M.Check_Slices (6, W, D (3 .. 8), D (3 .. 8)));
         Expect (M.Check_Slices (6, W (4 .. 44), D, D), "work");
         Expect (M.Check_Slices (6, W, D, D), "disp");
         Expect (M.Check_Slices (6, W, D (3 .. 8), D), "react");
         Assert
           (Display (M.Check_Slices (6, Empty, Empty, Empty))
            = "invalid input work: must hold at least n * (n + 1) values",
            "workspace text");
         Assert
           (Display (M.Check_Slices (6, W, Empty, Empty))
            = "invalid input disp: must hold one value per degree of freedom",
            "displacement text");
         Assert
           (Display (M.Check_Slices (6, W, D (3 .. 8), Empty))
            = "invalid input react: must hold one value per degree of freedom",
            "reaction text");
      end Slice_Checks;
      procedure Solve
        (A : in out Real_Array; B : in out Real_Array; Dof : Integer := -1)
      is
         F : constant Error := L.Ldlt_Solve (A, B);
      begin
         Assert
           ((if Dof < 0
             then F.Kind = Success
             else F.Kind = Unstable and then F.Dof = Dof),
            Display (F));
      end Solve;
      procedure Pivot_Checks is
         Limit : constant Real := Pivot_Ulps * Epsilon;
         A     : Real_Array := [4.0, 4.0, 4.0, 4.0 + 2.0 * Limit];
         B     : Real_Array := [0.0, 0.0];
      begin
         Solve (A, B, 1);
         A := [4.0, 0.0, 2.0, 1.0 + 2.0 * Limit];
         Solve (A, B);
         Assert (B = [0.0, 0.0], "zero right hand side");
         A := [1.0 + Limit, 0.0, 1.0, 1.0];
         Solve (A, B, 1);
         A := [1.0, 0.0, 1.0, 1.0 + 512.0 * Epsilon];
         Solve (A, B, 1);
      end Pivot_Checks;
      Nan            : constant Real := Real (To_Float ("nan"));
      Inf            : constant Real := Real (To_Float ("inf"));
      A              : Real_Array :=
        [4.0, 2.0, 0.0, 2.0, 5.0, 1.0, 0.0, 1.0, 3.0];
      B              : Real_Array := [0.0, -5.0, 7.0];
      C              : Real_Array (7 .. 11) := [2.0, Nan, 1.0, 2.0, 123.0];
      D              : Real_Array (4 .. 5) := [3.0, 3.0];
      Empty, Empty_B : Real_Array (1 .. 0);
      Singular       : Real_Array := [1.0, 1.0, 1.0, 1.0];
      Rhs            : Real_Array := [1.0, 1.0];
      S, T           : Real_Array := [1.0];
      Source         : constant Table :=
        Read
          (if Real'Machine_Mantissa = 24
           then "tests/fixtures/values_f32.tsv"
           else "tests/fixtures/values.tsv");
      Count          : Natural := 0;
   begin
      Model_Checks;
      Slice_Checks;
      Pivot_Checks;
      Expect (L.Ldlt_Solve (A, B));
      Assert (abs (B (0) - 1.0) <= 64.0 * Epsilon, "SPD x");
      Assert (abs (B (1) + 2.0) <= 64.0 * Epsilon, "SPD y");
      Assert (abs (B (2) - 3.0) <= 64.0 * Epsilon, "SPD z");
      Expect (L.Ldlt_Solve (C, D));
      Assert (D = [1.0, 1.0] and C (11) = 123.0, "lower only");
      Expect (L.Ldlt_Solve (Empty, Empty_B));
      Expect (L.Ldlt_Solve (C (7 .. 9), D), "a");
      Solve (Singular, Rhs, 1);
      for V of Real_Array'[-1.0, 0.0, Nan, Inf] loop
         S (0) := V;
         Solve (S, T, 0);
      end loop;
      Assert (M.Work_Len (6) = 42 and M.Work_Len (0) = 0, "work count");
      for Row in 1 .. Row_Count (Source) loop
         declare
            Fn     : constant String := Field (Source, Row, 1);
            Wanted : constant String := Field (Source, Row, 3);
         begin
            if Fn = "frame_solve"
              or Fn = "member_end_forces"
              or Fn = "truss_solve"
              or Fn = "bar_forces"
            then
               Expect
                 (Decode
                    (Field (Source, Row, 2),
                     Fn = "frame_solve" or Fn = "member_end_forces"),
                  (if Wanted'Length > 13
                   then Wanted (14 .. Wanted'Last)
                   else ""));
               Count := Count + 1;
            end if;
         end;
      end loop;
      Assert
        (Count = (if Real'Machine_Mantissa = 24 then 401 else 422),
         "every model fixture row");
   end Check_All;
   procedure Run (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      procedure Single is new Check_All (Float);
      procedure Double is new Check_All (Long_Float);
   begin
      Single;
      Double;
   end Run;
end Model_Tests;
