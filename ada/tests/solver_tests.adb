with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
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
   function Load (Path : String) return Table;
   function Load (Path : String) return Table is
      use Ada.Strings.Unbounded;
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String :=
        To_Unbounded_String
          ("function"
           & ASCII.HT
           & "args"
           & ASCII.HT
           & "error"
           & ASCII.HT
           & "o"
           & ASCII.HT
           & "scale"
           & ASCII.HT
           & "k"
           & ASCII.HT
           & "x"
           & ASCII.LF);
   begin
      if Ada.Strings.Fixed.Index (Path, "fixtures") > 0 then
         return Read (Path);
      end if;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (To_String (Text), Path);
   end Load;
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
         R : Positive;
      package Row_Case is
         procedure Run;
      end Row_Case;
      package body Row_Case is
         Name       : constant String := Field (Source, R, 1);
         Text       : constant String := Field (Source, R, 2);
         Sep        : constant Natural := Ada.Strings.Fixed.Index (Text, ";");
         A          : constant Wide_Array :=
           Numbers
             (Text (Text'First .. (if Sep = 0 then Text'Last else Sep - 1)));
         P          : constant Wide_Array :=
           Numbers ((if Sep = 0 then "0" else Text (Sep + 1 .. Text'Last)));
         Pos        : Natural := 7;
         function Next return Real;
         function Next return Real is
            V : constant Real := Real (A (Pos));
         begin
            Pos := Pos + 1;
            return V;
         end Next;
         function Index return Natural
         is (Natural (Next));
         Ns         : aliased Node_Array := [1 .. Natural (A (2)) => <>];
         Ms         : aliased Member_Array := [1 .. Natural (A (3)) => <>];
         Ss         : aliased Support_Array := [1 .. Natural (A (4)) => <>];
         Ls         : aliased Nodal_Load_Array := [1 .. Natural (A (5)) => <>];
         Fs         : aliased Member_Load_Array :=
           [1 .. Natural (A (6)) => <>];
         Item       : constant Frame :=
           (Ns'Unchecked_Access,
            Ms'Unchecked_Access,
            Ss'Unchecked_Access,
            Ls'Unchecked_Access,
            Fs'Unchecked_Access);
         Count      : constant Natural := 3 * Ns'Length;
         W          : Real_Array (1 .. Count * (Count + 1)) :=
           [others => Zero];
         U, V       : Real_Array (1 .. Count) := [others => Zero];
         Ax         : Real_Array (1 .. Ms'Length);
         Pr         : Real_Array (P'Range);
         Q          : F.Force_Array (1 .. Ms'Length);
         Y          : Wide_Array (0 .. 2 * Count + 6 * Ms'Length - 1);
         Iterations : Natural;

         Expected : constant String := Field (Source, R, 3);
         function Execute return Error;
         function Execute return Error is
         begin
            if Name = "frame_solve_with_axial" then
               return F.Frame_Solve_With_Axial (Item, Ax, W, U, V);
            elsif Name = "frame_solve_p_delta" then
               return
                 F.Frame_Solve_P_Delta
                   (Item,
                    200,
                    (if Real'Machine_Mantissa = 24
                     then Real (1.0E-5)
                     else Real (1.0E-12)),
                    Ax,
                    W,
                    U,
                    V,
                    Iterations);
            elsif Sep /= 0 then
               return F.Frame_Solve_Prescribed (Item, Pr, W, U, V);
            else
               return F.Frame_Solve (Item, W, U, V);
            end if;
         end Execute;
         procedure Prepare;
         procedure Prepare is
         begin
            for Node of Ns loop
               Node (0) := Next;
               Node (1) := Next;
            end loop;
            for M of Ms loop
               M.Start := Index;
               M.Finish := Index;
               M.E := Next;
               M.Area := Next;
               M.Inertia := Next;
               M.End_Releases := Release'Val (Index);
            end loop;
            for S of Ss loop
               S.Node := Index;
               for B of S.Fix loop
                  B := Next /= Zero;
               end loop;
               for K of S.Spring loop
                  K := Next;
               end loop;
            end loop;
            for L of Ls loop
               L.Node := Index;
               for X of L.Force loop
                  X := Next;
               end loop;
            end loop;
            for L of Fs loop
               L.Member_Index := Index;
               for X of L.Fef loop
                  X := Next;
               end loop;
            end loop;
            for X of Ax loop
               X := (if Pos <= A'Last then Next else Zero);
            end loop;
            for J in Pr'Range loop
               Pr (J) := Real (P (J));
            end loop;
         end Prepare;
         procedure Check (Fault : Error);
         procedure Check (Fault : Error) is
         begin
            if Expected /= "-" then
               Assert
                 ((if Expected = "Unstable"
                   then Fault.Kind = Unstable
                   elsif Expected = "NoValue"
                   then Fault.Kind = No_Value
                   else
                     Fault.Kind = Invalid_Input
                     and then (Expected = Fault.Name
                               or Expected = "InvalidInput:" & Fault.Name)),
                  Name & R'Image & " error " & Display (Fault));
               return;
            end if;
            Assert (Fault.Kind = Success, Name & R'Image & Display (Fault));
            for J in 0 .. Integer (Count) - 1 loop
               Y (J) := Long_Float (U (U'First + J));
               Y (Count + J) := Long_Float (V (V'First + J));
            end loop;
            for J in 0 .. Integer (Ms'Length) - 1 loop
               for K in 0 .. 5 loop
                  Y (2 * Count + 6 * J + K) :=
                    Long_Float (Q (Q'First + J) (K));
               end loop;
            end loop;
            declare
               O          : constant Wide_Array :=
                 Numbers (Field (Source, R, 4));
               Sc         : constant Wide_Array :=
                 Numbers (Field (Source, R, 5));
               X          : constant Wide_Array :=
                 Numbers (Field (Source, R, 7));
               K          : constant Long_Float :=
                 To_Float (Field (Source, R, 6));
               Pick       : constant Natural :=
                 Natural (A (0)) * Count + Natural (A (1));
               Value, Bnd : Long_Float;
            begin
               for J in O'Range loop
                  Value :=
                    Y
                      ((if Sep = 0
                          and Name in "frame_solve" | "member_end_forces"
                        then
                          (if Name = "member_end_forces"
                           then 2 * Count + Natural (A (1))
                           else Pick)
                        else J));
                  Bnd :=
                    Replay_Rules.Bound
                      (K,
                       Long_Float (Epsilon),
                       Sc (J),
                       (if O'Length = 1
                        then Long_Float (Min_Positive)
                        else 0.0));
                  Assert
                    (Replay_Rules.Route_O_Ok (Value, O (J), Bnd),
                     Name & R'Image & J'Image & " O");
                  Assert
                    (Replay_Rules.Route_X_Ok (Value, X (J), O (J), Bnd),
                     Name & R'Image & J'Image & " X");
               end loop;
            end;
         end Check;
         procedure Run is
         begin
            Prepare;
            declare
               Initial : constant Error := Execute;
               Fault   : constant Error :=
                 (if Initial.Kind = Success
                  then F.Member_End_Forces (Item, U, Q)
                  else Initial);
            begin
               Check (Fault);
            end;
         end Run;
      end Row_Case;
      procedure Run (Path : String) is
         Source : constant Table := Load (Path);
         Count  : Natural := 0;
      begin
         for R in 1 .. Row_Count (Source) loop
            if Field (Source, R, 1)
               in "frame_solve"
                | "member_end_forces"
                | "frame_solve_with_axial"
                | "frame_solve_p_delta"
                | "frame_solve_prescribed"
            then
               declare
                  package Current_Row is new Row_Case (Source, R);
               begin
                  Current_Row.Run;
               end;
               Count := Count + 1;
            end if;
         end loop;
         Assert
           (Count
            = (if Ada.Strings.Fixed.Index (Path, "fixtures") > 0
               then 270
               elsif Ada.Strings.Fixed.Index (Path, "p_delta") > 0
               then 26
               else 9),
            "all frame rows " & Path & Count'Image);
      end Run;
   end Cases;
   procedure Replay (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package Single is new Cases (Float, Float32);
      package Double is new Cases (Long_Float, Float64);
   begin
      Single.Run ("tests/fixtures/values_f32.tsv");
      Double.Run ("tests/fixtures/values.tsv");
      Single.Run ("tests/data/p_delta_f32.tsv");
      Double.Run ("tests/data/p_delta.tsv");
      Single.Run ("tests/data/frame_prescribed_f32.tsv");
      Double.Run ("tests/data/frame_prescribed.tsv");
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
   procedure Errors (Item : Float64.Frame);
   procedure Errors (Item : Float64.Frame) is
      package F is new Ricemath_Frame.Frames (Long_Float, Float64);
      use Float64;
      W                       : Real_Array (1 .. 42) := [others => 0.0];
      U, R                    : Real_Array (1 .. 6) := [others => 0.0];
      Empty, Empty_D, Empty_R : Real_Array (1 .. 0);
      None                    : F.Force_Array (1 .. 0);
      Ax                      : Real_Array := [0.0];
      Count                   : Natural;
      procedure Named (E : Error; Name : String);
      procedure Named (E : Error; Name : String) is
      begin
         Assert (E.Kind = Invalid_Input and then E.Name = Name, Name);
      end Named;
   begin
      Named (F.Frame_Solve (Item, Empty, Empty_D, Empty_R), "work");
      Named (F.Frame_Solve (Item, W, Empty_D, Empty_R), "disp");
      Named (F.Frame_Solve (Item, W, U, Empty), "react");
      Named (F.Member_End_Forces (Item, Empty, None), "disp");
      Named (F.Member_End_Forces (Item, U, None), "out");
      Named (F.Frame_Solve_With_Axial (Item, [], W, U, R), "axial");
      Named
        (F.Frame_Solve_P_Delta (Item, 0, 1.0, Ax, W, U, R, Count), "max_iter");
      Named (F.Frame_Solve_P_Delta (Item, 1, 0.0, Ax, W, U, R, Count), "tol");
      Assert
        (F.Frame_Solve_P_Delta (Item, 1, Epsilon, Ax, W, U, R, Count).Kind
         = No_Value,
         "no convergence");
      Named (F.Frame_Solve_Prescribed (Item, [0.0], W, U, R), "prescribed");
      Named
        (F.Frame_Solve_Prescribed (Item, [1 .. 6 => 1.0], W, U, R),
         "prescribed");
   end Errors;
   procedure Properties (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package F is new Ricemath_Frame.Frames (Long_Float, Float64);
      use Float64;
      Ns                      : aliased Node_Array := [[0.0, 0.0], [4.0, 0.0]];
      Ms                      : aliased Member_Array :=
        [(0, 1, 128.0, 2.0, 0.5, Neither)];
      Ss                      : aliased Support_Array :=
        [(0, [others => True], [others => 0.0])];
      Ls                      : aliased Nodal_Load_Array :=
        [(1, [0.0, -3.0, 0.0])];
      Fs                      : aliased Member_Load_Array := [];
      Item                    : constant Frame :=
        (Ns'Unchecked_Access,
         Ms'Unchecked_Access,
         Ss'Unchecked_Access,
         Ls'Unchecked_Access,
         Fs'Unchecked_Access);
      W                       : Real_Array (1 .. 42) := [others => 0.0];
      U, R                    : Real_Array (1 .. 6) := [others => 0.0];
      Saved                   : Real_Array (1 .. 6);
      Ax                      : Real_Array := [0.0];
      Q                       : F.Force_Array (1 .. 1);
      Empty, Empty_D, Empty_R : Real_Array (1 .. 0);
      Count                   : Natural;
      procedure Good (E : Error);
      procedure Good (E : Error) is
      begin
         Assert (E.Kind = Success, Display (E));
      end Good;
      procedure Named (E : Error; Name : String);
      procedure Named (E : Error; Name : String) is
      begin
         Assert (E.Kind = Invalid_Input and then E.Name = Name, Name);
      end Named;
   begin
      --  Given a cantilever, when solved, then closed forms hold.
      Good (F.Frame_Solve (Item, W, U, R));
      Assert (abs (U (5) + 1.0) <= 8.0 * Epsilon, "cantilever deflection");
      Assert (abs (R (3) - 12.0) <= 96.0 * Epsilon, "base moment");
      Saved := U;
      Good (F.Member_End_Forces (Item, U, Q));
      Assert (abs (Q (1) (1) - 3.0) < 1.0E-12, "shear");
      Good (F.Frame_Solve_With_Axial (Item, Ax, W, U, R));
      Assert
        ((for all J in U'Range => Replay_Rules.Same_Bits (U (J), Saved (J))),
         "zero axial bits");
      Good (F.Frame_Solve_Prescribed (Item, [1 .. 6 => -0.0], W, U, R));
      Assert
        ((for all J in U'Range => Replay_Rules.Same_Bits (U (J), Saved (J))),
         "zero prescription bits");
      Errors (Item);
      Ls (0).Force := [others => 0.0];
      Good (F.Frame_Solve_P_Delta (Item, 1, Epsilon, Ax, W, U, R, Count));
      Assert (Count = 1, "zero load one iteration");
      Good
        (F.Frame_Solve_Prescribed
           (Item, [0.125, 0.125, 0.0, 0.0, 0.0, 0.0], W, U, R));
      Good (F.Member_End_Forces (Item, U, Q));
      Assert
        ((for all X of Q (1) => abs X <= 128.0 * Epsilon),
         "rigid translation");
      Ms (0).End_Releases := Both;
      Assert (F.Frame_Solve (Item, W, U, R).Kind = Unstable, "mechanism");
      Ns (0) (0) := To_Float ("nan");
      Named
        (F.Frame_Solve_Prescribed (Item, [], Empty, Empty_D, Empty_R),
         "nodes");
   end Properties;
end Solver_Tests;
