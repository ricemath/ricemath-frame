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
   package Cases is
      procedure Run;
   end Cases;
   package body Cases is
      package N is new Numerics (Real);
      use N;
      package M is new Ricemath_Frame.Model (Real, N);
      package L is new Ricemath_Frame.Linalg (Real, N);
      function Decode (Text : String; Framed : Boolean) return Error;
      function Decode (Text : String; Framed : Boolean) return Error is
         package R is new Numerics (Real);
         package RM is new Ricemath_Frame.Model (Real, R);
         Data : constant Table :=
           Parse
             ("v"
              & ASCII.LF
              & Ada.Strings.Fixed.Translate
                  (Text, Ada.Strings.Maps.To_Mapping (",", ASCII.LF & "")),
              "m");
         function V (J : Positive) return Real
         is (Real (To_Float (Field (Data, J, 1))));
         function Id (J : Positive) return Natural
         is (Natural (V (J)));
         Nn   : constant Natural := Id (3);
         Ne   : constant Natural := Id (4);
         Ns   : constant Natural := Id (5);
         Nl   : constant Natural := Id (6);
         Nm   : constant Natural := (if Framed then Id (7) else 0);
         C    : constant Positive := (if Framed then 3 else 2);
         P    : constant Positive := (if Framed then 8 else 7);
         E    : constant Positive := P + 2 * Nn;
         S    : constant Positive := E + (if Framed then 6 else 4) * Ne;
         Ld   : constant Positive := S + (1 + 2 * C) * Ns;
         Ml   : constant Positive := Ld + (1 + C) * Nl;
         function At_E (J : Positive) return Positive
         is (E + (J - 1) * (if Framed then 6 else 4));
         function At_S (J : Positive) return Positive
         is (S + (J - 1) * (1 + 2 * C));
         function At_L (J : Positive) return Positive
         is (Ld + (J - 1) * (1 + C));
         Ps   : aliased R.Node_Array :=
           [for J in 1 .. Nn => [V (P + 2 * J - 2), V (P + 2 * J - 1)]];
         Bs   : aliased R.Bar_Array :=
           [for J in 1 .. Ne =>
              (Id (At_E (J)),
               Id (At_E (J) + 1),
               V (At_E (J) + 2),
               V (At_E (J) + 3))];
         Ms   : aliased R.Member_Array :=
           [for J in 1 .. (if Framed then Ne else 0) =>
              (Id (At_E (J)),
               Id (At_E (J) + 1),
               V (At_E (J) + 2),
               V (At_E (J) + 3),
               V (At_E (J) + 4),
               R.Release'Val (Id (At_E (J) + 5)))];
         Ss   : aliased R.Support_Array :=
           [for J in 1 .. Ns =>
              (Id (At_S (J)),
               [for K in 0 .. 2 => K < C and then V (At_S (J) + 1 + K) /= 0.0],
               [for K in 0 .. 2 =>
                  (if K < C then V (At_S (J) + 1 + C + K) else 0.0)])];
         Ls   : aliased R.Nodal_Load_Array :=
           [for J in 1 .. Nl =>
              (Id (At_L (J)),
               [for K in 0 .. 2 =>
                  (if K < C then V (At_L (J) + 1 + K) else 0.0)])];
         Mls  : aliased R.Member_Load_Array :=
           [for J in 1 .. Nm =>
              (Id (Ml + 7 * J - 7),
               [for K in 0 .. 5 => V (Ml + 7 * J - 6 + K)])];
      begin
         Assert (Row_Count (Data) = Ml - 1 + 7 * Nm, "decoded all fields");
         if Framed then
            return
              RM.Check
                (R.Frame'
                   (Ps'Access, Ms'Access, Ss'Access, Ls'Access, Mls'Access));
         end if;
         return
           RM.Check (R.Truss'(Ps'Access, Bs'Access, Ss'Access, Ls'Access));
      end Decode;
      procedure Expect (F : Error; Name : String := "") is
      begin
         Assert
           ((if Name = ""
             then F.Kind = Success
             else F.Kind = Invalid_Input and then F.Name = Name),
            Display (F));
      end Expect;
      --  Given a valid model, When a field changes, Then check its first error.
      procedure Model_Checks is
         package R is new Numerics (Real);
         package RM is new Ricemath_Frame.Model (Real, R);
         use R;
         Nan : constant Real := Real (To_Float ("nan"));
         Inf : constant Real := Real (To_Float ("inf"));
         Ps  : aliased Node_Array := [7 => [0.0, 0.0], 8 => [4.0, 0.0]];
         Bs  : aliased Bar_Array := [3 => (0, 1, 2.0, 3.0)];
         Ms  : aliased Member_Array := [4 => (0, 1, 2.0, 3.0, 4.0, Neither)];
         Ss  : aliased Support_Array :=
           [5 => (0, [others => False], [others => 0.0])];
         Ls  : aliased Nodal_Load_Array := [6 => (0, [1.0, -2.0, 0.0])];
         Fs  : aliased Member_Load_Array := [9 => (0, [others => 0.0])];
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
            Ps := [[0.0, 0.0], [4.0, 0.0]];
            Ms (4) := (0, 1, 2.0, 3.0, 4.0, Neither);
            Ss (5) := (0, [others => False], [others => 0.0]);
            Ls (6) := (0, [1.0, -2.0, 0.0]);
            Fs (9) := (0, [others => 0.0]);
            case J is
               when 1      =>
                  Ps (7) (1) := Nan;
                  Ms (4).Finish := 9;

               when 2      =>
                  Ms (4).Start := 2;

               when 3      =>
                  Ms (4).Finish := 2;

               when 4      =>
                  Ms (4).Finish := 0;

               when 5      =>
                  Ps (8) := Ps (7);

               when 6      =>
                  Ms (4).E := Inf;

               when 7      =>
                  Ms (4).Area := -1.0;

               when 8      =>
                  Ss (5).Node := 2;
                  Ls (6).Node := 2;

               when 9      =>
                  Ss (5).Spring (0) := -1.0;

               when 10     =>
                  Ss (5).Spring (0) := Nan;

               when 11     =>
                  Ss (5).Fix (0) := True;
                  Ss (5).Spring (0) := 1.0;

               when 12     =>
                  Ls (6).Node := 2;
                  Fs (9).Member_Index := 1;

               when 13     =>
                  Ls (6).Force (0) := Inf;

               when 14     =>
                  Fs (9).Member_Index := 1;

               when 15     =>
                  Fs (9).Fef (1) := Inf;

               when 16     =>
                  Ms (4).Inertia := 0.0;

               when 17     =>
                  Ss (5).Fix (2) := True;

               when 18     =>
                  Ss (5).Spring (2) := 3.0;

               when 19     =>
                  Ls (6).Force (2) := 1.0;

               when 20     =>
                  Ms (4).E := 0.0;

               when 21     =>
                  Ps (7) (0) := -Inf;

               when 22     =>
                  Ss (5).Spring (1) := Inf;

               when others =>
                  null;
            end case;
            Bs (3) := (Ms (4).Start, Ms (4).Finish, Ms (4).E, Ms (4).Area);
            Expect (RM.Check (F), (if J in 17 .. 19 then "" else Name (J)));
            Expect
              (RM.Check (T),
               (if Name (J) = "members"
                then (if J = 16 then "" else "bars")
                elsif Name (J) = "member_loads"
                then ""
                else Name (J)));
         end loop;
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
      procedure Pivot_Checks is
         Limit : constant Real := Pivot_Ulps * Epsilon;
         A     : Real_Array := [4.0, 4.0, 4.0, 4.0 + 2.0 * Limit];
         B     : Real_Array := [0.0, 0.0];
         procedure Unstable_At_One is
            Fault : constant Error := L.Ldlt_Solve (A, B);
         begin
            Assert
              (Fault.Kind = Unstable and then Fault.Dof = 1,
               "scaled pivot rejects");
         end Unstable_At_One;
      begin
         Unstable_At_One;
         A := [4.0, 0.0, 2.0, 1.0 + 2.0 * Limit];
         Expect (L.Ldlt_Solve (A, B));
         Assert (B = [0.0, 0.0], "zero right hand side");
         A := [1.0 + Limit, 0.0, 1.0, 1.0];
         Unstable_At_One;
         A := [1.0, 0.0, 1.0, 1.0 + 512.0 * Epsilon];
         Unstable_At_One;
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
      Fault          : constant Error := L.Ldlt_Solve (Singular, Rhs);
      Source         : constant Table :=
        Read
          (if Real'Machine_Mantissa = 24
           then "tests/fixtures/values_f32.tsv"
           else "tests/fixtures/values.tsv");
      Count          : Natural := 0;
      procedure Run is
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
         Assert (Fault.Kind = Unstable and then Fault.Dof = 1, "pivot");
         for V of Real_Array'[-1.0, 0.0, Nan, Inf] loop
            S (0) := V;
            declare
               E : constant Error := L.Ldlt_Solve (S, T);
            begin
               Assert (E.Kind = Unstable and then E.Dof = 0, "bad pivot");
            end;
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
      end Run;
   end Cases;
   procedure Run (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package Single is new Cases (Float);
      package Double is new Cases (Long_Float);
   begin
      Single.Run;
      Double.Run;
   end Run;
end Model_Tests;
