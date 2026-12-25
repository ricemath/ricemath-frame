with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ada.Characters.Handling;
with Ada.Text_IO;
with Ricemath_Frame.Thermal;
with Ricemath_Frame.Trusses;
with Ricemath_Frame.Element;

package body Thermal_Truss_Tests is
   use Ricemath_Frame;
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      File : String;
   package Cases is
      procedure Run;
   end Cases;
   package body Cases is
      use N;
      package Th is new Thermal (Real, N);
      package Tr is new Trusses (Real, N);
      package El is new Element (Real, N);
      procedure Named (E : Error; Name : String);
      procedure Named (E : Error; Name : String) is
      begin
         Assert (E.Kind = Invalid_Input and then E.Name = Name, Name);
      end Named;
      procedure Thermal_Properties;
      procedure Thermal_Properties is
      begin
         for Dt in -1 .. 1 loop
            for Grad in -1 .. 1 loop
               declare
                  X    : constant N.Vector_6 :=
                    Th.Fef_Thermal
                      (128.0, 0.5, 0.25, 0.125, Real (Dt), 0.0, 2.0)
                      .Value;
                  Y    : constant N.Vector_6 :=
                    Th.Fef_Thermal
                      (128.0, 0.5, 0.25, 0.125, 0.0, Real (Grad), 2.0)
                      .Value;
                  Z    : constant N.Vector_6 :=
                    Th.Fef_Thermal
                      (128.0, 0.5, 0.25, 0.125, Real (Dt), Real (Grad), 2.0)
                      .Value;
                  Free : constant N.Vector_6 :=
                    [0.0,
                     0.0,
                     0.0,
                     Real (Dt) / 2.0,
                     -Real (Grad) / 2.0,
                     -Real (Grad) / 4.0];
                  K    : constant El.Matrix_6 :=
                    El.Frame_Local_Stiffness (128.0, 0.5, 0.25, 4.0).Value;
               begin
                  Assert
                    (X (0) = -X (3) and Y (2) = -Y (5), "thermal balance");
                  for R in 0 .. 5 loop
                     declare
                        Sum : Real := 0.0;
                     begin
                        for C in 0 .. 5 loop
                           Sum := Sum - K (R, C) * Free (C);
                        end loop;
                        Assert (Z (R) = X (R) + Y (R), "superposition");
                        Assert (Z (R) = Sum, "restrained free expansion");
                     end;
                  end loop;
               end;
            end loop;
         end loop;
      end Thermal_Properties;
      procedure Errors;
      procedure Errors is
         A   : Real_Array (0 .. 6) := [others => 1.0];
         Nan : constant Real :=
           El.Helpers.From_F64 (Fixture_Reader.To_Float ("nan"));
         type Input is (E, Area, I, Alpha, Dt, Dt_Grad, Depth);
         function Name (J : Natural) return String
         is (if J = 1
             then "a"
             else
               Ada.Characters.Handling.To_Lower (Input'Image (Input'Val (J))));
      begin
         for J in A'Range loop
            A (J .. A'Last) := [others => Nan];
            Named
              (Th.Fef_Thermal (A (0), A (1), A (2), A (3), A (4), A (5), A (6))
                 .Fault,
               Name (J));
            A (J) := 1.0;
         end loop;
         Named
           (Th.Fef_Thermal (1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0).Fault, "depth");
         Assert
           (Th.Fef_Thermal (Real'Last, 2.0, 1.0, 1.0, 1.0, 0.0, 1.0).Kind
            = No_Value,
            "thermal overflow");
      end Errors;
      procedure Recovery;
      procedure Recovery is
         Ns      : aliased Node_Array := [[0.0, 0.0], [4.0, 0.0]];
         Bs      : aliased Bar_Array := [(0, 1, 8.0, 2.0)];
         Ss      : aliased Support_Array := [1 .. 0 => <>];
         Ls      : aliased Nodal_Load_Array := [1 .. 0 => <>];
         Item    : constant Truss :=
           (Ns'Unchecked_Access,
            Bs'Unchecked_Access,
            Ss'Unchecked_Access,
            Ls'Unchecked_Access);
         U       : Real_Array := [0.0, 0.0, 0.5, 0.0];
         Q       : Real_Array (3 .. 3) := [others => 0.0];
         Empty   : Real_Array (1 .. 0) := [others => 0.0];
         Empty_U : constant Real_Array (1 .. 0) := [others => 0.0];
         Nan     : constant Real :=
           El.Helpers.From_F64 (Fixture_Reader.To_Float ("nan"));
      begin
         Assert
           (Tr.Bar_Forces (Item, U, Q).Kind = Success and Q (3) = 2.0,
            "axial extension, arbitrary array bounds");
         Assert
           (Tr.Bar_Forces_Imposed (Item, [0.125], U, Q).Kind = Success
            and Q (3) = 0.0,
            "free initial strain");
         Assert
           (Tr.Bar_Forces_Imposed (Item, [0.0], U, Q).Kind = Success
            and Q (3) = 2.0,
            "zero strain preserves force");
         Named (Tr.Bar_Forces (Item, Empty_U, Empty), "disp");
         Named (Tr.Bar_Forces (Item, U, Empty), "out");
         Named
           (Tr.Bar_Forces_Imposed (Item, Empty_U, Empty_U, Empty), "strain");
         Named (Tr.Bar_Forces_Imposed (Item, [Nan], Empty_U, Empty), "strain");
         Ns (1) := [3.0, 4.0];
         U := [0.0, 0.0, 3.0, 4.0];
         Assert
           (Tr.Bar_Forces (Item, U, Q).Kind = Success
            and abs (Q (3) - 16.0) <= 16.0 * Epsilon,
            "inclined tension");
         U := [3.0, 4.0, 0.0, 0.0];
         Assert
           (Tr.Bar_Forces (Item, U, Q).Kind = Success
            and abs (Q (3) + 16.0) <= 16.0 * Epsilon,
            "inclined compression");
         U := [2.0, 3.0, 2.0, 3.0];
         Assert
           (Tr.Bar_Forces (Item, U, Q).Kind = Success and Q (3) = 0.0,
            "rigid translation");
         Assert
           (Tr.Bar_Forces_Imposed (Item, [Real'Last], U, Q).Kind = No_Value
            and Q (3) = 0.0,
            "strain overflow leaves base output");
         U (2) := Nan;
         Assert
           (Tr.Bar_Forces (Item, U, Q).Kind = No_Value, "nonfinite force");
         Ns (0) (0) := Nan;
         Named
           (Tr.Bar_Forces_Imposed (Item, Empty_U, Empty_U, Empty), "nodes");
      end Recovery;
      function Nums (S : String) return Real_Array;
      function Nums (S : String) return Real_Array is
         Count : Natural := (if S'Length = 0 then 0 else 1);
      begin
         for C of S loop
            if C = ',' then
               Count := Count + 1;
            end if;
         end loop;
         declare
            R     : Real_Array (0 .. Count - 1);
            Start : Positive := S'First;
            Index : Natural := 0;
         begin
            for J in S'First .. S'Last + 1 loop
               if Count > 0 and then (J > S'Last or else S (J) = ',') then
                  R (Index) :=
                    El.Helpers.From_F64
                      (Fixture_Reader.To_Float (S (Start .. J - 1)));
                  Index := Index + 1;
                  Start := J + 1;
               end if;
            end loop;
            return R;
         end;
      end Nums;
      function Part (S : String; Sep : Character; K : Positive) return String;
      function Part (S : String; Sep : Character; K : Positive) return String
      is
         Start : Positive := S'First;
         Seen  : Positive := 1;
      begin
         for J in S'First .. S'Last + 1 loop
            if J > S'Last or else S (J) = Sep then
               if Seen = K then
                  return S (Start .. J - 1);
               end if;
               Seen := Seen + 1;
               Start := J + 1;
            end if;
         end loop;
         return "";
      end Part;
      --  One generated row: solve, recover bar forces, compare to the oracle.
      procedure Imposed_Row
        (Kind, Spec, Out_Text, Scale_Text, K_Text : String);
      procedure Imposed_Row
        (Kind, Spec, Out_Text, Scale_Text, K_Text : String)
      is
         A       : constant Real_Array := Nums (Part (Spec, ';', 1));
         Strain  : constant Real_Array := Nums (Part (Spec, ';', 2));
         Presc   : Real_Array := Nums (Part (Spec, ';', 3));
         Nn      : constant Natural := Natural (A (2));
         Nb      : constant Natural := Natural (A (3));
         Ns_Cnt  : constant Natural := Natural (A (4));
         Nl      : constant Natural := Natural (A (5));
         Ns      : aliased Node_Array := [0 .. Nn - 1 => [0.0, 0.0]];
         Bs      : aliased Bar_Array := [0 .. Nb - 1 => (0, 0, 1.0, 1.0)];
         Ss      : aliased Support_Array :=
           [0 .. Ns_Cnt - 1 => (0, [others => False], [others => 0.0])];
         Ls      : aliased Nodal_Load_Array :=
           [0 .. Nl - 1 => (0, [others => 0.0])];
         No_Ss   : aliased Support_Array := [1 .. 0 => <>];
         Item    : Truss :=
           (Ns'Unchecked_Access,
            Bs'Unchecked_Access,
            Ss'Unchecked_Access,
            Ls'Unchecked_Access);
         Pos     : Natural := 6;
         Nan     : constant Real :=
           El.Helpers.From_F64 (Fixture_Reader.To_Float ("nan"));
         Inf     : constant Real :=
           El.Helpers.From_F64 (Fixture_Reader.To_Float ("inf"));
      begin
         pragma Unreferenced (Nan);
         for J in Ns'Range loop
            Ns (J) := [A (Pos), A (Pos + 1)];
            Pos := Pos + 2;
         end loop;
         for J in Bs'Range loop
            Bs (J) := (Natural (A (Pos)), Natural (A (Pos + 1)),
                       A (Pos + 2), A (Pos + 3));
            Pos := Pos + 4;
         end loop;
         for J in Ss'Range loop
            Ss (J) :=
              (Natural (A (Pos)),
               [A (Pos + 1) /= 0.0, A (Pos + 2) /= 0.0, False],
               [A (Pos + 3), A (Pos + 4), 0.0]);
            Pos := Pos + 5;
         end loop;
         for J in Ls'Range loop
            Ls (J) :=
              (Natural (A (Pos)), [A (Pos + 1), A (Pos + 2), 0.0]);
            Pos := Pos + 3;
         end loop;
         declare
            Dofs : constant Natural := 2 * Nn;
            W    : Real_Array (0 .. Dofs * (Dofs + 1) - 1);
            U    : Real_Array (0 .. Dofs - 1) := [others => 0.0];
            R    : Real_Array (0 .. Dofs - 1) := [others => 0.0];
            F    : Real_Array (0 .. Nb - 1) := [others => 0.0];
            Want : constant Real_Array :=
              (if Kind = "-" then Nums (Out_Text) else Nums (""));
            Sc   : constant Real_Array :=
              (if Kind = "-" then Nums (Scale_Text) else Nums (""));
            Tol  : constant Real :=
              (if Kind = "-"
               then
                 El.Helpers.From_F64 (Fixture_Reader.To_Float (K_Text))
                 * Epsilon
               else 0.0);
         begin
            if Kind = "strain" then
               Named
                 (Tr.Truss_Solve_Imposed
                    (Item, Real_Array'(1 .. 0 => 0.0), Presc, W, U, R),
                  "strain");
            elsif Kind = "prescribed" then
               Presc (0) := Inf;
               Named (Tr.Truss_Solve_Imposed (Item, Strain, Presc, W, U, R),
                      "prescribed");
            elsif Kind = "nonfixed" then
               Ss (0).Fix (0) := False;
               Named (Tr.Truss_Solve_Imposed (Item, Strain, Presc, W, U, R),
                      "prescribed");
            elsif Kind = "Unstable" then
               Item.Supports := No_Ss'Unchecked_Access;
               Presc := [others => 0.0];
               Assert
                 (Tr.Truss_Solve_Imposed (Item, Strain, Presc, W, U, R).Kind
                  = Unstable,
                  "mechanism is unstable");
            else
               Assert
                 (Tr.Truss_Solve_Imposed (Item, Strain, Presc, W, U, R).Kind
                  = Success,
                  "imposed solve");
               Assert
                 (Tr.Bar_Forces_Imposed (Item, Strain, U, F).Kind = Success,
                  "imposed bar forces");
               for J in Want'Range loop
                  declare
                     Y : constant Real :=
                       (if J < Dofs
                        then U (J)
                        elsif J < 2 * Dofs
                        then R (J - Dofs)
                        else F (J - 2 * Dofs));
                  begin
                     Assert
                       (abs (Y - Want (J)) <= Tol * Sc (J),
                        "oracle bound, row " & Kind);
                  end;
               end loop;
               Assert (Strain'Length = Nb, "strain per bar");
            end if;
         end;
      end Imposed_Row;
      procedure Imposed_Replay;
      procedure Imposed_Replay is
         use Ada.Text_IO;
         Data  : File_Type;
         First : String (1 .. 4096) := [others => ' '];
         Last  : Natural := 0;
         Rows  : Natural := 0;
         Fails : Natural := 0;
      begin
         Open (Data, In_File, File);
         while not End_Of_File (Data) loop
            declare
               Line : constant String := Get_Line (Data);
               Ht   : constant String := [1 => ASCII.HT];
               pragma Unreferenced (Ht);
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  declare
                     Spec : constant String := Part (Line, ASCII.HT, 3);
                     Kind : constant String := Part (Line, ASCII.HT, 4);
                  begin
                     if Last = 0 then
                        Last := Spec'Length;
                        First (1 .. Last) := Spec;
                     end if;
                     if Part (Line, ASCII.HT, 1) = "truss_solve_imposed"
                       or else Kind = "-"
                     then
                        if Kind = "-" then
                           Imposed_Row
                             (Kind, Spec, Part (Line, ASCII.HT, 5),
                              Part (Line, ASCII.HT, 6),
                              Part (Line, ASCII.HT, 7));
                        else
                           Imposed_Row
                             (Kind, First (1 .. Last),
                              Part (Line, ASCII.HT, 5),
                              Part (Line, ASCII.HT, 6),
                              Part (Line, ASCII.HT, 7));
                           Fails := Fails + 1;
                        end if;
                        Rows := Rows + 1;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Close (Data);
         Assert (Rows = 12 and then Fails = 4, "rows replayed");
      end Imposed_Replay;
      procedure Plain_Solve;
      procedure Plain_Solve is
         Ns   : aliased Node_Array := [[0.0, 0.0], [4.0, 0.0]];
         Bs   : aliased Bar_Array := [(0, 1, 8.0, 2.0)];
         Ss   : aliased Support_Array :=
           [(0, [True, True, False], [others => 0.0]),
            (1, [False, True, False], [others => 0.0])];
         Ls   : aliased Nodal_Load_Array := [(1, [2.0, 0.0, 0.0])];
         No_S : aliased Support_Array := [1 .. 0 => <>];
         Item : Truss :=
           (Ns'Unchecked_Access,
            Bs'Unchecked_Access,
            Ss'Unchecked_Access,
            Ls'Unchecked_Access);
         W    : Real_Array (0 .. 19) := [others => 0.0];
         U    : Real_Array (0 .. 3) := [others => 0.0];
         R    : Real_Array (0 .. 3) := [others => 0.0];
      begin
         Assert
           (Tr.Truss_Solve (Item, W, U, R).Kind = Success
            and U (2) = 0.5
            and R (0) = -2.0,
            "plain truss solve");
         Named (Tr.Truss_Solve (Item, W (0 .. 1), U, R), "work");
         Item.Supports := No_S'Unchecked_Access;
         Assert
           (Tr.Truss_Solve (Item, W, U, R).Kind = Unstable,
            "mechanism is unstable");
      end Plain_Solve;
      procedure Run is
      begin
         Thermal_Properties;
         Errors;
         Recovery;
         Imposed_Replay;
         Plain_Solve;
      end Run;
   end Cases;
   procedure Properties (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package Single is new Cases
        (Float, Float32, "tests/data/truss_imposed_f32.tsv");
      package Double is new Cases
        (Long_Float, Float64, "tests/data/truss_imposed.tsv");
   begin
      Single.Run;
      Double.Run;
   end Properties;
end Thermal_Truss_Tests;
