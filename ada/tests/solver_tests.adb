with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Replay_Rules;
with Ricemath_Frame.Frames;
with Ricemath_Frame.Float_Helpers;

package body Solver_Tests is
   use Ricemath_Frame;
   type Wide_Array is array (Natural range <>) of Long_Float;
   function Numbers (Text : String) return Wide_Array;
   function Numbers (Text : String) return Wide_Array is
      Count : Natural := 1;
      First : Positive := Text'First;
      Last  : Natural;
   begin
      for C of Text loop
         if C = ',' then
            Count := Count + 1;
         end if;
      end loop;
      return A : Wide_Array (0 .. Count - 1) do
         for V of A loop
            Last := Ada.Strings.Fixed.Index (Text, ",", First);
            if Last = 0 then
               Last := Text'Last + 1;
            end if;
            V := To_Float (Text (First .. Last - 1));
            First := Last + 1;
         end loop;
      end return;
   end Numbers;
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
   package Cases is
      procedure Run (Path : String);
   end Cases;
   package body Cases is
      use N;
      package F is new Ricemath_Frame.Frames (Real, N);
      generic
         Source : Table;
         Row : Positive;
      package Row_Case is
         procedure Run;
      end Row_Case;
      package body Row_Case is
         A        : constant Wide_Array := Numbers (Field (Source, Row, 2));
         function V (J : Natural) return Real
         is (Real (A (J)));
         function Id (J : Natural) return Natural
         is (Natural (A (J)));
         function Six (J : Natural) return Vector_6
         is ([V (J), V (J + 1), V (J + 2), V (J + 3), V (J + 4), V (J + 5)]);
         Pos      : Natural := 7;
         Ns       : aliased Node_Array := [1 .. Id (2) => <>];
         Ms       : aliased Member_Array := [1 .. Id (3) => <>];
         Ss       : aliased Support_Array := [1 .. Id (4) => <>];
         Ls       : aliased Nodal_Load_Array := [1 .. Id (5) => <>];
         Fs       : aliased Member_Load_Array := [1 .. Id (6) => <>];
         Item     : constant Frame :=
           (Ns'Unchecked_Access,
            Ms'Unchecked_Access,
            Ss'Unchecked_Access,
            Ls'Unchecked_Access,
            Fs'Unchecked_Access);
         Count    : constant Natural := 3 * Ns'Length;
         W        : Real_Array (1 .. Count * (Count + 1)) := [others => Zero];
         U, R     : Real_Array (1 .. Count) := [others => Zero];
         Q        : F.Force_Array (1 .. Ms'Length);
         Name     : constant String := Field (Source, Row, 1);
         Expected : constant String := Field (Source, Row, 3);
         procedure Prepare;
         procedure Prepare is
         begin
            for P of Ns loop
               P := [V (Pos), V (Pos + 1)];
               Pos := Pos + 2;
            end loop;
            for M of Ms loop
               M :=
                 (Id (Pos),
                  Id (Pos + 1),
                  V (Pos + 2),
                  V (Pos + 3),
                  V (Pos + 4),
                  Release'Val (Id (Pos + 5)));
               Pos := Pos + 6;
            end loop;
            for S of Ss loop
               S :=
                 (Id (Pos),
                  [V (Pos + 1) /= Zero,
                   V (Pos + 2) /= Zero,
                   V (Pos + 3) /= Zero],
                  [V (Pos + 4), V (Pos + 5), V (Pos + 6)]);
               Pos := Pos + 7;
            end loop;
            for L of Ls loop
               L := (Id (Pos), [V (Pos + 1), V (Pos + 2), V (Pos + 3)]);
               Pos := Pos + 4;
            end loop;
            for L of Fs loop
               L := (Id (Pos), Six (Pos + 1));
               Pos := Pos + 7;
            end loop;
         end Prepare;
         procedure Check (E : Error);
         procedure Check (E : Error) is
            Label : constant String := Name & Row'Image;
         begin
            if Expected /= "-" then
               Assert
                 ((if Expected = "Unstable"
                   then E.Kind = Unstable
                   elsif Expected = "NoValue"
                   then E.Kind = No_Value
                   else
                     E.Kind = Invalid_Input
                     and then Expected = "InvalidInput:" & E.Name),
                  Label & Display (E));
            else
               Assert (E.Kind = Success, Label & Display (E));
               declare
                  J : constant Natural := Id (1);
                  Y : constant Long_Float :=
                    Long_Float
                      ((if Name = "member_end_forces"
                        then Q (1 + J / 6) (J mod 6)
                        elsif Id (0) = 0
                        then U (1 + J)
                        else R (1 + J)));
                  O : constant Long_Float := To_Float (Field (Source, Row, 4));
                  B : constant Long_Float :=
                    Replay_Rules.Bound
                      (To_Float (Field (Source, Row, 6)),
                       Long_Float (Epsilon),
                       To_Float (Field (Source, Row, 5)),
                       Long_Float (Min_Positive));
               begin
                  Assert (Replay_Rules.Route_O_Ok (Y, O, B), Label & " O");
                  Assert
                    (Replay_Rules.Route_X_Ok
                       (Y, To_Float (Field (Source, Row, 7)), O, B),
                     Label & " X");
               end;
            end if;
         end Check;
         procedure Run is
         begin
            Prepare;
            declare
               Solved : constant Error := F.Frame_Solve (Item, W, U, R);
               E      : constant Error :=
                 (if Solved.Kind = Success and Name = "member_end_forces"
                  then F.Member_End_Forces (Item, U, Q)
                  else Solved);
            begin
               Check (E);
            end;
         end Run;
      end Row_Case;
      procedure Run (Path : String) is
         Source : constant Table := Read (Path);
         Counts : array (Boolean) of Natural := [others => 0];
      begin
         for Row in 1 .. Row_Count (Source) loop
            if Field (Source, Row, 1) in "frame_solve" | "member_end_forces"
            then
               declare
                  package Current_Row is new Row_Case (Source, Row);
                  Ends : constant Boolean :=
                    Field (Source, Row, 1) = "member_end_forces";
               begin
                  Current_Row.Run;
                  Counts (Ends) := Counts (Ends) + 1;
               end;
            end if;
         end loop;
         Assert (Counts (False) = 156 and Counts (True) = 114, "all rows");
      end Run;
   end Cases;
   procedure Replay (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package Single is new Cases (Float, Float32);
      package Double is new Cases (Long_Float, Float64);
   begin
      Single.Run ("tests/fixtures/values_f32.tsv");
      Double.Run ("tests/fixtures/values.tsv");
   end Replay;
   procedure Portal (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package F is new Ricemath_Frame.Frames (Long_Float, Float64);
      use Float64;
      Ns    : aliased Node_Array :=
        [[0.0, 0.0], [0.0, 3.0], [4.0, 3.0], [4.0, 0.0]];
      Ms    : aliased Member_Array :=
        [(0, 1, 128.0, 2.0, 0.5, Neither),
         (1, 2, 128.0, 2.0, 0.5, End_Release),
         (3, 2, 128.0, 2.0, 0.5, Neither)];
      Ss    : aliased Support_Array :=
        [(0, [others => True], [others => 0.0]),
         (3, [others => True], [others => 0.0])];
      Ls    : aliased Nodal_Load_Array := [(1, [5.0, -2.0, 1.0])];
      Fs    : aliased Member_Load_Array :=
        [(1, [0.0, 6.0, 4.0, 0.0, 6.0, -4.0])];
      Item  : constant Frame :=
        (Ns'Unchecked_Access,
         Ms'Unchecked_Access,
         Ss'Unchecked_Access,
         Ls'Unchecked_Access,
         Fs'Unchecked_Access);
      W     : Real_Array (1 .. 156) := [others => 0.0];
      U, R  : Real_Array (0 .. 11) := [others => 0.0];
      Q     : F.Force_Array (0 .. 2);
      Total : Vector_3 := [5.0, -14.0, -38.0];
      package H is new Ricemath_Frame.Float_Helpers (Long_Float);
   begin
      --  Given a loaded portal, when solved, then forces balance.
      Assert (F.Frame_Solve (Item, W, U, R).Kind = Success, "portal");
      Assert (F.Member_End_Forces (Item, U, Q).Kind = Success, "ends");
      for J in Ns'Range loop
         Total (0) := Total (0) + R (3 * J);
         Total (1) := Total (1) + R (3 * J + 1);
         Total (2) :=
           Total (2)
           + R (3 * J + 2)
           + Ns (J) (0) * R (3 * J + 1)
           - Ns (J) (1) * R (3 * J);
      end loop;
      Assert ((for all V of Total => abs V <= 1.0E-9), "global balance");
      for J in Ms'Range loop
         declare
            M : constant Member := Ms (J);
            V : constant Vector_6 := Q (J);
            L : constant Long_Float :=
              H.Hypot
                (Ns (M.Finish) (0) - Ns (M.Start) (0),
                 Ns (M.Finish) (1) - Ns (M.Start) (1));
         begin
            Assert (abs (V (0) + V (3)) <= 1.0E-9, "axial balance");
            Assert
              (abs (V (1) + V (4) - (if J = 1 then 12.0 else 0.0)) <= 1.0E-9,
               "shear balance");
            Assert
              (abs (V (2) + V (5) + L * V (4) - (if J = 1 then 24.0 else 0.0))
               <= 1.0E-9,
               "moment balance");
         end;
      end loop;
      Assert (Replay_Rules.Same_Bits (Q (1) (5), 0.0), "released moment");
   end Portal;
   procedure Properties (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package F is new Ricemath_Frame.Frames (Long_Float, Float64);
      use Float64;
      Ns                        : aliased Node_Array :=
        [[0.0, 0.0], [4.0, 0.0]];
      Ms                        : aliased Member_Array :=
        [(0, 1, 128.0, 2.0, 0.5, Neither)];
      Ss                        : aliased Support_Array :=
        [(0, [others => True], [others => 0.0]),
         (1, [others => False], [others => 0.0])];
      Ls                        : aliased Nodal_Load_Array :=
        [(1, [0.0, -3.0, 0.0])];
      Fs                        : aliased Member_Load_Array := [];
      Item                      : constant Frame :=
        (Ns'Unchecked_Access,
         Ms'Unchecked_Access,
         Ss'Unchecked_Access,
         Ls'Unchecked_Access,
         Fs'Unchecked_Access);
      W                         : Real_Array (1 .. 42) := [others => 0.0];
      U, R                      : Real_Array (1 .. 6) := [others => 0.0];
      Empty_W, Empty_U, Empty_R : Real_Array (1 .. 0);
      None                      : F.Force_Array (1 .. 0);
      procedure Named (E : Error; Name : String);
      procedure Named (E : Error; Name : String) is
      begin
         Assert (E.Kind = Invalid_Input and then E.Name = Name, Name);
      end Named;
   begin
      --  Given a cantilever, when solved, then closed forms hold.
      Assert (F.Frame_Solve (Item, W, U, R).Kind = Success, "cantilever");
      Assert (abs (U (5) + 1.0) <= 8.0 * Epsilon, "deflection");
      Assert (abs (R (3) - 12.0) <= 96.0 * Epsilon, "base moment");
      Named (F.Frame_Solve (Item, Empty_W, Empty_U, Empty_R), "work");
      Named (F.Frame_Solve (Item, W, Empty_U, Empty_R), "disp");
      Named (F.Frame_Solve (Item, W, U, Empty_R), "react");
      Named (F.Member_End_Forces (Item, Empty_U, None), "disp");
      Named (F.Member_End_Forces (Item, U, None), "out");
      Ms (0).End_Releases := Both;
      Ss (0).Fix := [True, True, False];
      Ss (1).Fix := [True, True, False];
      declare
         E : constant Error := F.Frame_Solve (Item, W, U, R);
      begin
         Assert (E.Kind = Unstable and then E.Dof = 2, "global pivot");
      end;
      Ns (0) (0) := To_Float ("nan");
      Named (F.Frame_Solve (Item, Empty_W, Empty_U, Empty_R), "nodes");
      Ns (0) (0) := 0.0;
      Ms (0).End_Releases := Neither;
      Ss (0).Fix := [others => True];
      Ss (1).Fix := [others => False];
      --  Given zero axial and zero prescription, when solved, then the
      --  result equals the plain solve bit for bit.
      declare
         U2, R2 : Real_Array (1 .. 6) := [others => 0.0];
         Zero_6 : constant Real_Array (1 .. 6) := [others => 0.0];
         Axial  : Real_Array (1 .. 1) := [others => 1.0];
         Count  : Natural;
      begin
         Assert (F.Frame_Solve (Item, W, U, R).Kind = Success, "plain");
         Assert
           (F.Frame_Solve_With_Axial (Item, [0.0], W, U2, R2).Kind = Success,
            "axial");
         Assert (U2 = U and then R2 = R, "axial zero same bits");
         U2 := [others => 1.0];
         Assert
           (F.Frame_Solve_Prescribed (Item, Zero_6, W, U2, R2).Kind = Success,
            "prescribed");
         Assert (U2 = U and then R2 = R, "prescribed zero same bits");
         Named (F.Frame_Solve_With_Axial (Item, Empty_U, W, U2, R2), "axial");
         Named
           (F.Frame_Solve_Prescribed (Item, Empty_U, W, U2, R2), "prescribed");
         Named
           (F.Frame_Solve_Prescribed
              (Item, [0.0, 0.0, 0.0, 0.0, 1.0, 0.0], W, U2, R2),
            "prescribed");
         Named
           (F.Frame_Solve_P_Delta (Item, 0, 1.0E-6, Axial, W, U2, R2, Count),
            "max_iter");
         Named
           (F.Frame_Solve_P_Delta (Item, 5, 0.0, Axial, W, U2, R2, Count),
            "tol");
         declare
            E : constant Error :=
              F.Frame_Solve_P_Delta
                (Item, 50, 1.0E-9, Axial, W, U2, R2, Count);
         begin
            Assert (E.Kind = Success and then Count >= 1, "p-delta");
         end;
      end;
      --  Given a settlement of the fixed base, when solved, then the tip
      --  moves with the base.
      declare
         U2, R2 : Real_Array (1 .. 6) := [others => 0.0];
      begin
         Assert
           (F.Frame_Solve_Prescribed
              (Item, [0.0, 0.5, 0.0, 0.0, 0.0, 0.0], W, U2, R2)
              .Kind
            = Success,
            "settlement");
         Assert (abs (U2 (2) - 0.5) <= 8.0 * Epsilon, "base value");
      end;
   end Properties;
end Solver_Tests;
