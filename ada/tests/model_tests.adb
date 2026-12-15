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
      procedure Expect (F : Error; Name : String := "");
      procedure Expect (F : Error; Name : String := "") is
      begin
         Assert
           ((if Name = ""
             then F.Kind = Success
             else F.Kind = Invalid_Input and then F.Name = Name),
            Display (F));
      end Expect;
      --  Given valid models, When fields change, Then report the first bad slice.
      procedure Model_Checks;
      procedure Model_Checks is
         package R is new Numerics (Real);
         package RM is new Ricemath_Frame.Model (Real, R);
         Nan : constant Real := Real (To_Float ("nan"));
         Inf : constant Real := Real (To_Float ("inf"));
         Ps  : aliased R.Node_Array (7 .. 8);
         Bs  : aliased R.Bar_Array (3 .. 3);
         Ms  : aliased R.Member_Array (4 .. 4);
         Ss  : aliased R.Support_Array (5 .. 5);
         Ls  : aliased R.Nodal_Load_Array (6 .. 6);
         Fs  : aliased R.Member_Load_Array (9 .. 9);
         T   : constant R.Truss :=
           (Ps'Access, Bs'Access, Ss'Access, Ls'Access);
         F   : constant R.Frame :=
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
               R.Neither);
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
            Fn : constant String := Field (Source, Row, 1);
         begin
            Assert
              (Fn
               not in "ldlt_solve"
                    | "work_len"
                    | "check_slices"
                    | "truss_check"
                    | "frame_check",
               "direct fixture needs replay");
         end;
      end loop;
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
