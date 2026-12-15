with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Ricemath_Frame;   use Ricemath_Frame;
with Ricemath_Frame.Model;
with Ricemath_Frame.Linalg;

procedure Model_Tests (Object : in out Fixture_Tests.Test) is
   pragma Unreferenced (Object);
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
      Nan      : constant Real := Real (To_Float ("nan"));
      Inf      : constant Real := Real (To_Float ("inf"));
      Nodes    : aliased Node_Array := [[0.0, 0.0], [4.0, 0.0]];
      Bars     : aliased Bar_Array := [(0, 1, 2.0, 3.0)];
      Members  : aliased Member_Array := [(0, 1, 2.0, 3.0, 4.0, Neither)];
      Supports : aliased Support_Array :=
        [(0, [others => False], [others => 0.0])];
      Loads    : aliased Nodal_Load_Array := [(0, [others => 0.0])];
      Ml       : aliased Member_Load_Array := [(0, [others => 0.0])];
      Tr       : constant Truss :=
        (Nodes'Access, Bars'Access, Supports'Access, Loads'Access);
      Fr       : constant Frame :=
        (Nodes'Access,
         Members'Access,
         Supports'Access,
         Loads'Access,
         Ml'Access);
      procedure Expect (Fault : Error; Name : String := "");
      procedure Solver;
      procedure Pivots;
      procedure Change (J : Natural);
      procedure Change (J : Natural) is
      begin
         case J is
            when 0      =>
               Nodes (0) (0) := Nan;
               Members (0).Finish := 9;

            when 1      =>
               Members (0).Finish := 2;

            when 2      =>
               Members (0).Start := 2;

            when 3      =>
               Members (0).Finish := 0;

            when 4      =>
               Nodes (1) := Nodes (0);

            when 5      =>
               Members (0).E := Inf;

            when 6      =>
               Members (0).Area := -1.0;

            when 7      =>
               Supports (0).Node := 2;
               Loads (0).Node := 2;

            when 8      =>
               Supports (0).Spring (0) := -1.0;

            when 9      =>
               Supports (0).Spring (0) := Nan;

            when 10     =>
               Supports (0).Fix (0) := True;
               Supports (0).Spring (0) := 1.0;

            when 11     =>
               Loads (0).Node := 2;
               Ml (0).Member_Index := 1;

            when 12     =>
               Loads (0).Force (0) := Inf;

            when 13     =>
               Ml (0).Member_Index := 1;

            when others =>
               Ml (0).Fef (1) := Inf;
         end case;
      end Change;
      procedure Models;
      procedure Slices;
      procedure Expect (Fault : Error; Name : String := "") is
      begin
         if Name = "" then
            Assert (Fault.Kind = Success, Display (Fault));
         else
            Assert (Fault.Kind = Invalid_Input, "expected " & Name);
            Assert (Fault.Name = Name, Display (Fault));
         end if;
      end Expect;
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
         Assert (abs (B (0) - 1.0) <= 64.0 * Epsilon, "SPD x");
         Assert (abs (B (1) + 2.0) <= 64.0 * Epsilon, "SPD y");
         Assert (abs (B (2) - 3.0) <= 64.0 * Epsilon, "SPD z");
         Expect (L.Ldlt_Solve (C, D));
         Assert (D = [1.0, 1.0] and C (11) = 123.0, "lower only");
         Expect (L.Ldlt_Solve (Empty, Empty_B));
         Expect (L.Ldlt_Solve (Short, D), "a");
      end Solver;
      procedure Pivots is
         Limit : constant Real := Pivot_Ulps * Epsilon;
         A     : Real_Array (0 .. 3);
         B     : Real_Array (0 .. 1) := [others => 0.0];
         S     : Real_Array (0 .. 0);
         T     : Real_Array (0 .. 0) := [1.0];
      begin
         for J in 0 .. 3 loop
            A :=
              (case J is
                 when 0      => [1.0, 1.0, 1.0, 1.0],
                 when 1      => [4.0, 4.0, 4.0, 4.0 + 2.0 * Limit],
                 when 2      => [1.0 + Limit, 0.0, 1.0, 1.0],
                 when others => [4.0, 0.0, 2.0, 1.0 + 2.0 * Limit]);
            declare
               F : constant Error := L.Ldlt_Solve (A, B);
            begin
               if J = 3 then
                  Expect (F);
                  Assert (B = [0.0, 0.0], "exact zero RHS");
               else
                  Assert
                    (F.Kind = Unstable and then F.Dof = 1, "scaled pivot");
               end if;
            end;
         end loop;
         for J in 0 .. 3 loop
            S (0) :=
              (case J is
                 when 0      => -1.0,
                 when 1      => 0.0,
                 when 2      => Nan,
                 when others => Inf);
            declare
               F : constant Error := L.Ldlt_Solve (S, T);
            begin
               Assert (F.Kind = Unstable and then F.Dof = 0, "bad pivot");
            end;
         end loop;
      end Pivots;
      procedure Models is
         procedure Both (Name : String := "");
         procedure Both (Name : String := "") is
         begin
            Expect (M.Check (Fr), Name);
            Expect
              (M.Check (Tr),
               (if Name = "members"
                then "bars"
                elsif Name = "member_loads"
                then ""
                else Name));
         end Both;
      begin
         Both;
         Assert (M.Dofs (Tr) = 4 and M.Dofs (Fr) = 6, "dofs");
         for J in 0 .. 14 loop
            Nodes := [[0.0, 0.0], [4.0, 0.0]];
            Members := [(0, 1, 2.0, 3.0, 4.0, Neither)];
            Supports := [(0, [others => False], [others => 0.0])];
            Loads := [(0, [others => 0.0])];
            Ml := [(0, [others => 0.0])];
            Change (J);
            Bars :=
              [(Members (0).Start,
                Members (0).Finish,
                Members (0).E,
                Members (0).Area)];
            Both
              ((if J = 0
                then "nodes"
                elsif J <= 6
                then "members"
                elsif J <= 10
                then "supports"
                elsif J <= 12
                then "loads"
                else "member_loads"));
         end loop;
         Ml := [(0, [others => 0.0])];
         Members (0).Inertia := 0.0;
         Expect (M.Check (Fr), "members");
         Supports (0).Fix (2) := True;
         Expect (M.Check (Tr), "supports");
         Supports (0).Fix (2) := False;
         Supports (0).Spring (2) := 1.0;
         Expect (M.Check (Tr), "supports");
         Supports (0).Spring (2) := 0.0;
         Loads (0).Force (2) := 1.0;
         Expect (M.Check (Tr), "loads");
      end Models;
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
      procedure Run is
      begin
         Solver;
         Pivots;
         Models;
         Slices;
      end Run;
   end Cases;
   package Single is new Cases (Float);
   package Double is new Cases (Long_Float);
begin
   Single.Run;
   Double.Run;
end Model_Tests;
