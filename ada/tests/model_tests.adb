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
      subtype Real_Array is N.Real_Array;
      package M is new Ricemath_Frame.Model (Real, N);
      package L is new Ricemath_Frame.Linalg (Real, N);
      function Decode
        (Text : String; Framed : Boolean; Trussed : Boolean := False)
         return Error;
      function Decode
        (Text : String; Framed : Boolean; Trussed : Boolean := False)
         return Error
      is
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
         if Framed and then not Trussed then
            return
              RM.Check
                (Frame'
                   (Ps'Access, Ms'Access, Ss'Access, Ls'Access, Mls'Access));
         end if;
         Assert
           (RM.Dofs (Truss'(Ps'Access, Bs'Access, Ss'Access, Ls'Access))
            = 2 * Nn,
            "dofs");
         return RM.Check (Truss'(Ps'Access, Bs'Access, Ss'Access, Ls'Access));
      end Decode;
      procedure Expect (F : Error; Name : String := "");
      procedure Expect (F : Error; Name : String := "") is
      begin
         Assert
           ((if Name = ""
             then F.Kind = Success
             else F.Kind = Invalid_Input and then F.Name = Name),
            Display (F));
      end Expect;
      --  Given valid models, When fields change, Then name the bad slice.
      procedure Model_Checks;
      procedure Model_Checks is
         procedure Check
           (Name       : String := "";
            Ps         : String := "0,0,4,0";
            El         : String := "0,1,2,3,4,0";
            S          : String := "0,0,0,0,0,0,0";
            L          : String := "0,1,-2,0";
            F          : String := "0,0,0,0,0,0,0";
            Truss_Name : String := "same");
         procedure Check
           (Name       : String := "";
            Ps         : String := "0,0,4,0";
            El         : String := "0,1,2,3,4,0";
            S          : String := "0,0,0,0,0,0,0";
            L          : String := "0,1,-2,0";
            F          : String := "0,0,0,0,0,0,0";
            Truss_Name : String := "same")
         is
            Text : constant String :=
              "0,0,2,1,1,1,1," & Ps & "," & El & "," & S & "," & L & "," & F;
         begin
            Expect (Decode (Text, True), Name);
            Expect
              (Decode (Text, True, True),
               (if Truss_Name /= "same"
                then Truss_Name
                elsif Name = "members"
                then "bars"
                elsif Name = "member_loads"
                then ""
                else Name));
         end Check;
      begin
         Check;
         Check ("nodes", Ps => "0,nan,4,0", El => "0,9,2,3,4,0");
         Check ("nodes", Ps => "-inf,0,4,0");
         Check ("members", El => "2,1,2,3,4,0");
         Check ("members", El => "0,2,2,3,4,0");
         Check ("members", El => "0,0,2,3,4,0");
         Check ("members", Ps => "0,0,0,0");
         Check ("members", El => "0,1,inf,3,4,0");
         Check ("members", El => "0,1,0,3,4,0");
         Check ("members", El => "0,1,2,-1,4,0");
         Check ("members", El => "0,1,2,3,0,0", Truss_Name => "");
         Check ("supports", S => "2,0,0,0,0,0,0", L => "2,0,0,0");
         Check ("supports", S => "0,0,0,0,-1,0,0");
         Check ("supports", S => "0,0,0,0,nan,0,0");
         Check ("supports", S => "0,0,0,0,0,inf,0");
         Check ("supports", S => "0,1,0,0,1,0,0");
         Check (S => "0,0,0,1,0,0,0", Truss_Name => "supports");
         Check (S => "0,0,0,0,0,0,3", Truss_Name => "supports");
         Check (L => "0,0,0,1", Truss_Name => "loads");
         Check ("loads", L => "2,0,0,0", F => "1,0,0,0,0,0,0");
         Check ("loads", L => "0,inf,0,0");
         Check ("member_loads", F => "1,0,0,0,0,0,0");
         Check ("member_loads", F => "0,0,inf,0,0,0,0");
         Expect (Decode ("0,0,0,0,0,0", False));
         Expect (Decode ("0,0,0,0,0,0,0", True));
      end Model_Checks;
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
      end Slice_Checks;
      procedure System (A, B, Want : Real_Array; Dof : Integer := -1);
      procedure System (A, B, Want : Real_Array; Dof : Integer := -1) is
         Matrix : Real_Array := A;
         X      : Real_Array := B;
         F      : constant Error := L.Ldlt_Solve (Matrix, X);
      begin
         if Dof >= 0 then
            Assert (F.Kind = Unstable and then F.Dof = Dof, Display (F));
         else
            Expect (F);
            Assert
              ((for all J in X'Range =>
                  abs (X (J) - Want (J)) <= 64.0 * N.Epsilon),
               "solution");
            Assert
              ((for all J in A'First + B'Length**2 .. A'Last =>
                  Matrix (J) = A (J)),
               "trailing storage");
         end if;
      end System;
      Nan    : constant Real := Real (To_Float ("nan"));
      Inf    : constant Real := Real (To_Float ("inf"));
      Limit  : constant Real := N.Pivot_Ulps * N.Epsilon;
      Short  : Real_Array := [1.0, 1.0, 1.0];
      Rhs    : Real_Array := [1.0, 1.0];
      Source : constant Table :=
        Read
          (if Real'Machine_Mantissa = 24
           then "tests/fixtures/values_f32.tsv"
           else "tests/fixtures/values.tsv");
      Count  : Natural := 0;
   begin
      Model_Checks;
      Slice_Checks;
      System
        ([4.0, 2.0, 0.0, 2.0, 5.0, 1.0, 0.0, 1.0, 3.0],
         [0.0, -5.0, 7.0],
         [1.0, -2.0, 3.0]);
      System
        ([7 => 2.0, 8 => Nan, 9 => 1.0, 10 => 2.0, 11 => 123.0],
         [4 => 3.0, 5 => 3.0],
         [4 => 1.0, 5 => 1.0]);
      System ([], [], []);
      System ([1.0, 1.0, 1.0, 1.0], [1.0, 1.0], [], 1);
      for V of Real_Array'[-1.0, 0.0, Nan, Inf] loop
         System ([V], [1.0], [], 0);
      end loop;
      System ([4.0, 4.0, 4.0, 4.0 + 2.0 * Limit], [0.0, 0.0], [], 1);
      System ([4.0, 0.0, 2.0, 1.0 + 2.0 * Limit], [0.0, 0.0], [0.0, 0.0]);
      System ([1.0 + Limit, 0.0, 1.0, 1.0], [0.0, 0.0], [], 1);
      System ([1.0, 0.0, 1.0, 1.0 + 512.0 * N.Epsilon], [1.0, 1.0], [], 1);
      Expect (L.Ldlt_Solve (Short, Rhs), "a");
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
