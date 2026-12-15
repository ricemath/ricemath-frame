with Ada.Strings.Fixed;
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
         use R;
         package RM is new Ricemath_Frame.Model (Real, R);
         Cursor     : Positive := Text'First;
         function Next return Real;
         function Next return Real is
            Last  : Natural := Ada.Strings.Fixed.Index (Text, ",", Cursor);
            First : constant Positive := Cursor;
         begin
            if Last = 0 then
               Last := Text'Last + 1;
            end if;
            Cursor := Last + 1;
            return Real (To_Float (Text (First .. Last - 1)));
         end Next;
         function Index return Natural
         is (Natural (Next));
         Kind       : constant Natural := Index;
         Entry_No   : constant Natural := Index;
         pragma Unreferenced (Kind, Entry_No);
         Nn         : constant Natural := Index;
         Ne         : constant Natural := Index;
         Ns         : constant Natural := Index;
         Nl         : constant Natural := Index;
         Nm         : constant Natural := (if Framed then Index else 0);
         Points     : aliased R.Node_Array := [1 .. Nn => [others => 0.0]];
         Bs         : aliased R.Bar_Array := [1 .. Ne => (0, 0, 0.0, 0.0)];
         Ms         : aliased R.Member_Array :=
           [1 .. Ne => (0, 0, 0.0, 0.0, 0.0, R.Neither)];
         Ss         : aliased R.Support_Array :=
           [1 .. Ns => (0, [others => False], [others => 0.0])];
         Ls         : aliased R.Nodal_Load_Array :=
           [1 .. Nl => (0, [others => 0.0])];
         Mls        : aliased R.Member_Load_Array :=
           [1 .. Nm => (0, [others => 0.0])];
         Components : constant Natural := (if Framed then 3 else 2);
      begin
         for P of Points loop
            for V of P loop
               V := Next;
            end loop;
         end loop;
         for J in Bs'Range loop
            Bs (J).Start := Index;
            Bs (J).Finish := Index;
            Bs (J).E := Next;
            Bs (J).Area := Next;
            Ms (J) :=
              (Bs (J).Start,
               Bs (J).Finish,
               Bs (J).E,
               Bs (J).Area,
               1.0,
               R.Neither);
            if Framed then
               Ms (J).Inertia := Next;
               Ms (J).End_Releases := R.Release'Val (Index);
            end if;
         end loop;
         for S of Ss loop
            S := (Index, [others => False], [others => 0.0]);
            for J in 0 .. Components - 1 loop
               S.Fix (J) := Next /= 0.0;
            end loop;
            for J in 0 .. Components - 1 loop
               S.Spring (J) := Next;
            end loop;
         end loop;
         for Load of Ls loop
            Load := (Index, [others => 0.0]);
            for J in 0 .. Components - 1 loop
               Load.Force (J) := Next;
            end loop;
         end loop;
         for Load of Mls loop
            Load.Member_Index := Index;
            for V of Load.Fef loop
               V := Next;
            end loop;
         end loop;
         Assert (Cursor = Text'Last + 2, "decoded all fields");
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
