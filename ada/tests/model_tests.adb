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
         Data   : constant Table :=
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
         Nn     : constant Natural := Id (3);
         Ne     : constant Natural := Id (4);
         Ns     : constant Natural := Id (5);
         Nl     : constant Natural := Id (6);
         Nm     : constant Natural := (if Framed then Id (7) else 0);
         C      : constant Positive := (if Framed then 3 else 2);
         P      : constant Positive := (if Framed then 8 else 7);
         E      : constant Positive := P + 2 * Nn;
         S      : constant Positive := E + (if Framed then 6 else 4) * Ne;
         Ld     : constant Positive := S + (1 + 2 * C) * Ns;
         Ml     : constant Positive := Ld + (1 + C) * Nl;
         function At_E (J : Positive) return Positive
         is (E + (J - 1) * (if Framed then 6 else 4));
         function At_S (J : Positive) return Positive
         is (S + (J - 1) * (1 + 2 * C));
         function At_L (J : Positive) return Positive
         is (Ld + (J - 1) * (1 + C));
         Points : aliased R.Node_Array :=
           [for J in 1 .. Nn => [V (P + 2 * J - 2), V (P + 2 * J - 1)]];
         Bs     : aliased R.Bar_Array :=
           [for J in 1 .. Ne =>
              (Id (At_E (J)),
               Id (At_E (J) + 1),
               V (At_E (J) + 2),
               V (At_E (J) + 3))];
         Ms     : aliased R.Member_Array :=
           [for J in 1 .. (if Framed then Ne else 0) =>
              (Id (At_E (J)),
               Id (At_E (J) + 1),
               V (At_E (J) + 2),
               V (At_E (J) + 3),
               V (At_E (J) + 4),
               R.Release'Val (Id (At_E (J) + 5)))];
         Ss     : aliased R.Support_Array :=
           [for J in 1 .. Ns =>
              (Id (At_S (J)),
               [for K in 0 .. 2 => K < C and then V (At_S (J) + 1 + K) /= 0.0],
               [for K in 0 .. 2 =>
                  (if K < C then V (At_S (J) + 1 + C + K) else 0.0)])];
         Ls     : aliased R.Nodal_Load_Array :=
           [for J in 1 .. Nl =>
              (Id (At_L (J)),
               [for K in 0 .. 2 =>
                  (if K < C then V (At_L (J) + 1 + K) else 0.0)])];
         Mls    : aliased R.Member_Load_Array :=
           [for J in 1 .. Nm =>
              (Id (Ml + 7 * J - 7),
               [for K in 0 .. 5 => V (Ml + 7 * J - 6 + K)])];
      begin
         Assert (Row_Count (Data) = Ml - 1 + 7 * Nm, "decoded all fields");
         if Framed then
            return
              RM.Check
                (R.Frame'
                   (Points'Access,
                    Ms'Access,
                    Ss'Access,
                    Ls'Access,
                    Mls'Access));
         end if;
         return
           RM.Check (R.Truss'(Points'Access, Bs'Access, Ss'Access, Ls'Access));
      end Decode;
      procedure Expect
        (Fault : Error; Name : String := ""; Reason : String := "");
      procedure Expect
        (Fault : Error; Name : String := ""; Reason : String := "") is
      begin
         Assert
           ((if Name = ""
             then Fault.Kind = Success
             else Fault.Kind = Invalid_Input and then Fault.Name = Name),
            Display (Fault) & " expected " & Name);
         if Reason /= "" then
            Assert
              (Fault.Kind = Invalid_Input and then Fault.Reason = Reason,
               "error reason: " & Display (Fault));
         end if;
      end Expect;
      --  Given valid fields, when one field changes, then name the first
      --  invalid slice. These cases port the Rust model unit tests.
      package Model_Cases is
         procedure Run;
      end Model_Cases;
      package body Model_Cases is
         package R is new Numerics (Real);
         use R;
         package RM is new Ricemath_Frame.Model (Real, R);
         Points   : aliased R.Node_Array := [7 => [0.0, 0.0], 8 => [4.0, 0.0]];
         Bars     : aliased R.Bar_Array := [3 => (0, 1, 2.0, 3.0)];
         Members  : aliased R.Member_Array :=
           [4 => (0, 1, 2.0, 3.0, 4.0, R.Neither)];
         Supports : aliased R.Support_Array :=
           [5 => (0, [others => False], [others => 0.0])];
         Loads    : aliased R.Nodal_Load_Array := [6 => (0, [1.0, -2.0, 0.0])];
         Mloads   : aliased R.Member_Load_Array := [9 => (0, [others => 0.0])];
         Tr       : constant R.Truss :=
           (Points'Access, Bars'Access, Supports'Access, Loads'Access);
         Fr       : constant R.Frame :=
           (Points'Access,
            Members'Access,
            Supports'Access,
            Loads'Access,
            Mloads'Access);
         procedure Both (Name : String := ""; Reason : String := "");
         procedure Both (Name : String := ""; Reason : String := "") is
         begin
            Expect
              (RM.Check (Tr),
               (if Name = "members"
                then "bars"
                elsif Name = "member_loads"
                then ""
                else Name),
               (if Name = "member_loads" then "" else Reason));
            Expect (RM.Check (Fr), Name, Reason);
         end Both;
         function Reason (Test : Positive) return String
         is (case Test is
               when 1 | 21                  =>
                 "every coordinate must be finite",
               when 2 .. 4                  =>
                 "a node index is out of range, or start equals end",
               when 5                       =>
                 "the two end nodes are at one point",
               when 6 .. 7 | 16 | 20        =>
                 "a value must be finite and greater than 0",
               when 8                       => "a node index is out of range",
               when 9 .. 11 | 17 .. 18 | 22 =>
                 "a spring must be finite and at least 0, "
                 & "not on a fixed component, and a truss support "
                 & "has no rotation component",
               when 12 .. 13 | 19           =>
                 "a node index is out of range, a value is not finite, "
                 & "or a truss load has a moment",
               when 14                      =>
                 "a member index is out of range",
               when others                  => "must be finite");
         procedure Empty_Models;
         procedure Empty_Models is
            package E is new Numerics (Real);
            package EM is new Ricemath_Frame.Model (Real, E);
            Ps  : aliased E.Node_Array := [];
            Bs  : aliased E.Bar_Array := [];
            Ms  : aliased E.Member_Array := [];
            Ss  : aliased E.Support_Array := [];
            Ls  : aliased E.Nodal_Load_Array := [];
            Mls : aliased E.Member_Load_Array := [];
            T   : constant E.Truss :=
              (Ps'Access, Bs'Access, Ss'Access, Ls'Access);
            F   : constant E.Frame :=
              (Ps'Access, Ms'Access, Ss'Access, Ls'Access, Mls'Access);
         begin
            Expect (EM.Check (T));
            Expect (EM.Check (F));
            Assert (EM.Dofs (T) = 0 and EM.Dofs (F) = 0, "empty dofs");
         end Empty_Models;
         procedure Change_First (Test : Positive);
         procedure Change_First (Test : Positive) is
         begin
            case Test is
               when 1      =>
                  Points (7) (1) := Real (To_Float ("nan"));
                  Members (4).Finish := 9;
                  Bars (3).Finish := 9;

               when 2      =>
                  Members (4).Start := 2;
                  Bars (3).Start := 2;

               when 3      =>
                  Members (4).Finish := 2;
                  Bars (3).Finish := 2;

               when 4      =>
                  Members (4).Finish := 0;
                  Bars (3).Finish := 0;

               when 5      =>
                  Points (8) := Points (7);

               when 6      =>
                  Members (4).E := Real (To_Float ("inf"));
                  Bars (3).E := Members (4).E;

               when 7      =>
                  Members (4).Area := -1.0;
                  Bars (3).Area := -1.0;

               when 8      =>
                  Supports (5).Node := 2;
                  Loads (6).Node := 2;

               when 9      =>
                  Supports (5).Spring (0) := -1.0;

               when 10     =>
                  Supports (5).Spring (0) := Real (To_Float ("nan"));

               when 11     =>
                  Supports (5).Fix (0) := True;
                  Supports (5).Spring (0) := 1.0;

               when others =>
                  null;
            end case;
         end Change_First;
         procedure Change_Last (Test : Positive);
         procedure Change_Last (Test : Positive) is
         begin
            case Test is
               when 12     =>
                  Loads (6).Node := 2;
                  Mloads (9).Member_Index := 1;

               when 13     =>
                  Loads (6).Force (0) := Real (To_Float ("inf"));

               when 14     =>
                  Mloads (9).Member_Index := 1;

               when 15     =>
                  Mloads (9).Fef (1) := Real (To_Float ("inf"));

               when 16     =>
                  Members (4).Inertia := 0.0;

               when 17     =>
                  Supports (5).Fix (2) := True;

               when 18     =>
                  Supports (5).Spring (2) := 3.0;

               when 19     =>
                  Loads (6).Force (2) := 1.0;

               when 20     =>
                  Members (4).E := 0.0;
                  Bars (3).E := 0.0;

               when 21     =>
                  Points (7) (0) := Real (To_Float ("-inf"));

               when 22     =>
                  Supports (5).Spring (1) := Real (To_Float ("inf"));

               when others =>
                  null;
            end case;
         end Change_Last;
         procedure Run is
         begin
            Assert (RM.Dofs (Tr) = 4 and RM.Dofs (Fr) = 6, "dof counts");
            Both;
            Empty_Models;
            for Test in 1 .. 22 loop
               Points := [[0.0, 0.0], [4.0, 0.0]];
               Bars (3) := (0, 1, 2.0, 3.0);
               Members (4) := (0, 1, 2.0, 3.0, 4.0, R.Neither);
               Supports (5) := (0, [others => False], [others => 0.0]);
               Loads (6) := (0, [1.0, -2.0, 0.0]);
               Mloads (9) := (0, [others => 0.0]);
               Change_First (Test);
               Change_Last (Test);
               if Test in 16 .. 19 then
                  Expect
                    (RM.Check (Tr),
                     (if Test = 16
                      then ""
                      elsif Test = 19
                      then "loads"
                      else "supports"));
                  Expect
                    (RM.Check (Fr), (if Test = 16 then "members" else ""));
               else
                  Both
                    ((case Test is
                        when 1 | 21       => "nodes",
                        when 2 .. 7 | 20  => "members",
                        when 8 .. 11 | 22 => "supports",
                        when 12 .. 13     => "loads",
                        when others       => "member_loads"),
                     Reason (Test));
               end if;
            end loop;
         end Run;
      end Model_Cases;
      --  Given dimensionless lengths, when checked, then values are ignored
      --  and work, disp, react errors keep the Rust order and texts.
      procedure Slice_Checks;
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
      --  Given pivots near the scaled threshold, when factoring, then the
      --  original diagonal sets a strict limit (Rust regression port).
      procedure Pivot_Checks;
      procedure Pivot_Checks is
         Limit : constant Real := Pivot_Ulps * Epsilon;
         A     : Real_Array := [4.0, 4.0, 4.0, 4.0 + 2.0 * Limit];
         B     : Real_Array := [0.0, 0.0];
         procedure Unstable_At_One;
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
      P              : constant String := "0,0,2,1,0,0,";
      F              : constant String := "0,0,2,1,0,0,1,0,0,4,0,0,1,2,3,4,0,";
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
         Model_Cases.Run;
         Slice_Checks;
         Pivot_Checks;
         Expect (Decode (P & "nan,0,4,0,0,9,2,3", False), "nodes");
         Expect (Decode (P & "0,0,4,0,0,0,2,3", False), "bars");
         Expect (Decode (P & "0,0,4,0,2,1,2,3", False), "bars");
         Expect (Decode (F & "1,0,0,0,0,0,0", True), "member_loads");
         Expect (Decode (F & "0,0,inf,0,0,0,0", True), "member_loads");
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
         Expect (M.Check_Slices (2, A, D, D));
         Expect (M.Check_Slices (2, A (0 .. 4), D, D), "work");
         Expect (M.Check_Slices (2, A, D (4 .. 4), D), "disp");
         Expect (M.Check_Slices (2, A, D, D (4 .. 4)), "react");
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
