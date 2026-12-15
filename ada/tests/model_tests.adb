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
                  (Text, Ada.Strings.Maps.To_Mapping (",", [1 => ASCII.LF])),
              "model");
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
      procedure Expect (Fault : Error; Name : String := "");
      procedure Expect (Fault : Error; Name : String := "") is
      begin
         Assert
           (Fault.Kind = (if Name = "" then Success else Invalid_Input),
            Display (Fault) & " expected " & Name);
         if Name /= "" then
            Assert (Fault.Name = Name, Display (Fault));
         end if;
      end Expect;
      procedure Models;
      procedure Models is
         P : constant String := "0,0,2,1,0,0,";
         F : constant String := "0,0,2,1,0,0,1,0,0,4,0,0,1,2,3,4,0,";
      begin
         --  Fixture replay covers slice errors; these add missing Rust edges.
         Expect (Decode (P & "nan,0,4,0,0,9,2,3", False), "nodes");
         Expect (Decode (P & "0,0,4,0,0,0,2,3", False), "bars");
         Expect (Decode (P & "0,0,4,0,2,1,2,3", False), "bars");
         Expect (Decode (F & "1,0,0,0,0,0,0", True), "member_loads");
         Expect (Decode (F & "0,0,inf,0,0,0,0", True), "member_loads");
         Expect (Decode ("0,0,0,0,0,0", False));
         Expect (Decode ("0,0,0,0,0,0,0", True));
      end Models;
      Nan : constant Real := Real (To_Float ("nan"));
      Inf : constant Real := Real (To_Float ("inf"));
      procedure Solver;
      procedure Solver is
         A       : Real_Array := [4.0, 2.0, 0.0, 2.0, 5.0, 1.0, 0.0, 1.0, 3.0];
         B       : Real_Array := [0.0, -5.0, 7.0];
         C       : Real_Array (7 .. 11) := [2.0, Nan, 1.0, 2.0, 123.0];
         D       : Real_Array (4 .. 5) := [3.0, 3.0];
         Empty   : Real_Array (1 .. 0);
         Empty_B : Real_Array (1 .. 0);
         Short   : Real_Array := [1.0, 1.0, 1.0];
      begin
         Expect (L.Ldlt_Solve (A, B));
         Assert
           (A = [4.0, 2.0, 0.0, 0.5, 4.0, 1.0, 0.0, 0.25, 2.75],
            "L, D and upper products");
         Assert (abs (B (0) - 1.0) <= 64.0 * Epsilon, "SPD x");
         Assert (abs (B (1) + 2.0) <= 64.0 * Epsilon, "SPD y");
         Assert (abs (B (2) - 3.0) <= 64.0 * Epsilon, "SPD z");
         Expect (L.Ldlt_Solve (C, D));
         Assert (D = [1.0, 1.0] and C (11) = 123.0, "lower only");
         Expect (L.Ldlt_Solve (Empty, Empty_B));
         Expect (L.Ldlt_Solve (Short, D), "a");
      end Solver;
      procedure Pivots;
      procedure Pivots is
         A : Real_Array := [1.0, 1.0, 1.0, 1.0];
         B : Real_Array := [1.0, 1.0];
         S : Real_Array := [-1.0];
         T : Real_Array := [1.0];
         F : constant Error := L.Ldlt_Solve (A, B);
      begin
         Assert (F.Kind = Unstable and then F.Dof = 1, "singular pivot");
         for V of Real_Array'[-1.0, 0.0, Nan, Inf] loop
            S (0) := V;
            declare
               E : constant Error := L.Ldlt_Solve (S, T);
            begin
               Assert (E.Kind = Unstable and then E.Dof = 0, "bad pivot");
            end;
         end loop;
      end Pivots;
      procedure Slices;
      procedure Slices is
         W : constant Real_Array (5 .. 47) := [others => 0.0];
         D : constant Real_Array (2 .. 8) := [others => 0.0];
      begin
         Assert (M.Work_Len (6) = 42 and M.Work_Len (0) = 0, "work count");
         Expect (M.Check_Slices (6, W, D (2 .. 7), D (2 .. 7)));
         Expect (M.Check_Slices (6, W (5 .. 45), D, D), "work");
         Expect (M.Check_Slices (6, W, D (2 .. 6), D), "disp");
         Expect (M.Check_Slices (6, W, D, D), "disp");
         Expect (M.Check_Slices (6, W, D (2 .. 7), D), "react");
         Expect (M.Check_Slices (6, W, D (2 .. 7), D (2 .. 6)), "react");
         Expect (M.Check_Slices (0, W (1 .. 0), D (1 .. 0), D (1 .. 0)));
      end Slices;
      procedure Replay;
      procedure Replay is
         Source : constant Table :=
           Read
             (if Real'Machine_Mantissa = 24
              then "tests/fixtures/values_f32.tsv"
              else "tests/fixtures/values.tsv");
         Count  : Natural := 0;
      begin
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
      end Replay;
      procedure Run is
      begin
         Solver;
         Pivots;
         Models;
         Slices;
         Replay;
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
