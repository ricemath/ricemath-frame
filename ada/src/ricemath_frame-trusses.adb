with Ricemath_Frame.Model;
with Ricemath_Frame.Linalg;

package body Ricemath_Frame.Trusses is
   use N;
   package Modl is new Model (Real, N);
   package Lin is new Linalg (Real, N);
   function Get (A : Real_Array; J : Natural) return Real
   is (if J < A'Length then A (A'First + J) else Zero);
   function Axial
     (Item : Truss; B : Bar; U : Real_Array; Strain : Real)
      return El.Directions.Result
   is
      D : constant El.Directions.Result :=
        El.Direction
          (Item.Nodes (Item.Nodes'First + B.Start),
           Item.Nodes (Item.Nodes'First + B.Finish));
   begin
      if D.Kind /= Success then
         return D;
      end if;
      declare
         C     : constant Real := D.Value (0);
         S     : constant Real := D.Value (1);
         P     : constant Real := B.E * (B.Area / D.Value (2));
         Force : Real :=
           P
           * (C
              * (Get (U, 2 * B.Finish) - Get (U, 2 * B.Start))
              + S * (Get (U, 2 * B.Finish + 1) - Get (U, 2 * B.Start + 1)));
      begin
         if Strain /= Zero then
            Force := Force - B.E * B.Area * Strain;
         end if;
         if not El.Helpers.Is_Finite (Force) then
            return (No_Value, 0, 42, El.Overflow);
         end if;
         return (Success, 0, 0, [C, S, Force]);
      end;
   end Axial;
   function Bar_Forces
     (Item : Truss; U : Real_Array; Output : in out Real_Array) return Error
   is
      Checked : constant Error := Modl.Check (Item);
   begin
      if Checked.Kind /= Success then
         return Checked;
      elsif U'Length /= Modl.Dofs (Item) then
         return
           El.Invalid ("disp", "must hold one value per degree of freedom");
      elsif Output'Length /= Item.Bars'Length then
         return El.Invalid ("out", "must hold one value per bar");
      end if;
      for J in 0 .. Integer (Item.Bars'Length) - 1 loop
         declare
            V : constant El.Directions.Result :=
              Axial (Item, Item.Bars (Item.Bars'First + J), U, Zero);
         begin
            if V.Kind /= Success then
               return V.Fault;
            end if;
            Output (Output'First + J) := V.Value (2);
         end;
      end loop;
      return (Success, 0, 0);
   end Bar_Forces;
   function Bar_Forces_Imposed
     (Item : Truss; Strain, U : Real_Array; Output : in out Real_Array)
      return Error
   is
      Checked : constant Error := Modl.Check (Item);
   begin
      if Checked.Kind /= Success then
         return Checked;
      elsif Strain'Length /= Item.Bars'Length then
         return El.Invalid ("strain", "must hold one value per bar");
      end if;
      for X of Strain loop
         if not El.Helpers.Is_Finite (X) then
            return El.Finite ("strain", X);
         end if;
      end loop;
      declare
         Base : constant Error := Bar_Forces (Item, U, Output);
      begin
         if Base.Kind /= Success then
            return Base;
         end if;
      end;
      for J in 0 .. Integer (Item.Bars'Length) - 1 loop
         if Get (Strain, J) /= Zero then
            declare
               B : constant Bar := Item.Bars (Item.Bars'First + J);
               V : constant Real :=
                 Output (Output'First + J) - B.E * B.Area * Get (Strain, J);
            begin
               if not El.Helpers.Is_Finite (V) then
                  return El.Overflow;
               end if;
               Output (Output'First + J) := V;
            end;
         end if;
      end loop;
      return (Success, 0, 0);
   end Bar_Forces_Imposed;
   function Fixed (Item : Truss; D : Natural) return Boolean
   is (for some S of Item.Supports.all =>
         S.Node = D / 2 and then S.Fix (D mod 2));
   function Spring (Item : Truss; D : Natural) return Real;
   function Spring (Item : Truss; D : Natural) return Real is
      K : Real := Zero;
   begin
      for S of Item.Supports.all loop
         if S.Node = D / 2 then
            K := K + S.Spring (D mod 2);
         end if;
      end loop;
      return K;
   end Spring;
   function Free (Item : Truss; D : Natural) return Integer;
   function Free (Item : Truss; D : Natural) return Integer is
      Count : Natural := 0;
   begin
      if Fixed (Item, D) then
         return -1;
      end if;
      for J in 0 .. Integer (D) - 1 loop
         if not Fixed (Item, J) then
            Count := Count + 1;
         end if;
      end loop;
      return Count;
   end Free;
   function Assemble
     (Item : Truss; Strain, Presc : Real_Array; Mat, Rhs : in out Real_Array)
      return Error;
   function Assemble
     (Item : Truss; Strain, Presc : Real_Array; Mat, Rhs : in out Real_Array)
      return Error
   is
      Nf      : constant Natural := Rhs'Length;
      Empty_U : constant Real_Array (1 .. 0) := [];
   begin
      Mat := [others => Zero];
      Rhs := [others => Zero];
      for J in 0 .. Integer (Item.Bars'Length) - 1 loop
         declare
            B           : constant Bar := Item.Bars (Item.Bars'First + J);
            Sn          : constant Real := Get (Strain, J);
            Kg          : constant El.Matrix_4_Results.Result :=
              El.Truss_Global_Stiffness
                (B.E,
                 B.Area,
                 Item.Nodes (Item.Nodes'First + B.Start),
                 Item.Nodes (Item.Nodes'First + B.Finish));
            Ds          : constant array (0 .. 3) of Natural :=
              [2 * B.Start, 2 * B.Start + 1, 2 * B.Finish, 2 * B.Finish + 1];
            C, S, Force : Real := Zero;
         begin
            if Kg.Kind /= Success then
               return Kg.Fault;
            end if;
            if Sn /= Zero then
               declare
                  V : constant El.Directions.Result :=
                    Axial (Item, B, Empty_U, Sn);
               begin
                  if V.Kind /= Success then
                     return V.Fault;
                  end if;
                  C := V.Value (0);
                  S := V.Value (1);
                  Force := V.Value (2);
               end;
            end if;
            for R in 0 .. 3 loop
               declare
                  Load : constant Real :=
                    (case R is
                       when 0      => -C * Force,
                       when 1      => -S * Force,
                       when 2      => C * Force,
                       when others => S * Force);
                  I    : constant Integer := Free (Item, Ds (R));
               begin
                  if I >= 0 then
                     if Load /= Zero then
                        Rhs (Rhs'First + I) := Rhs (Rhs'First + I) + (-Load);
                     end if;
                     for Q in 0 .. 3 loop
                        declare
                           K : constant Integer := Free (Item, Ds (Q));
                        begin
                           if K >= 0 then
                              Mat (Mat'First + I * Nf + K) :=
                                Mat (Mat'First + I * Nf + K) + Kg.Value (R, Q);
                           elsif Get (Presc, Ds (Q)) /= Zero then
                              Rhs (Rhs'First + I) :=
                                Rhs (Rhs'First + I)
                                + (-(Kg.Value (R, Q) * Get (Presc, Ds (Q))));
                           end if;
                        end;
                     end loop;
                  end if;
               end;
            end loop;
         end;
      end loop;
      for L of Item.Loads.all loop
         for J in 0 .. 1 loop
            declare
               I : constant Integer := Free (Item, 2 * L.Node + J);
            begin
               if I >= 0 then
                  Rhs (Rhs'First + I) := Rhs (Rhs'First + I) + L.Force (J);
               end if;
            end;
         end loop;
      end loop;
      for D in 0 .. Integer (Item.Nodes'Length) * 2 - 1 loop
         declare
            I : constant Integer := Free (Item, D);
         begin
            if I >= 0 then
               Mat (Mat'First + I * Nf + I) :=
                 Mat (Mat'First + I * Nf + I) + Spring (Item, D);
            end if;
         end;
      end loop;
      return (Success, 0, 0);
   end Assemble;
   function Recover
     (Item : Truss; Strain, U : Real_Array; Rct : in out Real_Array)
      return Error;
   function Recover
     (Item : Truss; Strain, U : Real_Array; Rct : in out Real_Array)
      return Error is
   begin
      Rct := [others => Zero];
      for J in 0 .. Integer (Item.Bars'Length) - 1 loop
         declare
            B : constant Bar := Item.Bars (Item.Bars'First + J);
            V : constant El.Directions.Result :=
              Axial (Item, B, U, Get (Strain, J));
         begin
            if V.Kind /= Success then
               return V.Fault;
            end if;
            declare
               C  : constant Real := V.Value (0);
               S  : constant Real := V.Value (1);
               F  : constant Real := V.Value (2);
               Ds : constant array (0 .. 3) of Natural :=
                 [2 * B.Start,
                  2 * B.Start + 1,
                  2 * B.Finish,
                  2 * B.Finish + 1];
               Vs : constant array (0 .. 3) of Real :=
                 [-(C * F), -(S * F), C * F, S * F];
            begin
               for R in 0 .. 3 loop
                  if Fixed (Item, Ds (R)) then
                     Rct (Rct'First + Ds (R)) :=
                       Rct (Rct'First + Ds (R)) + Vs (R);
                  end if;
               end loop;
            end;
         end;
      end loop;
      for L of Item.Loads.all loop
         for J in 0 .. 1 loop
            declare
               D : constant Natural := 2 * L.Node + J;
            begin
               if Fixed (Item, D) then
                  Rct (Rct'First + D) := Rct (Rct'First + D) + (-L.Force (J));
               end if;
            end;
         end loop;
      end loop;
      for D in 0 .. Integer (Rct'Length) - 1 loop
         if not Fixed (Item, D) then
            Rct (Rct'First + D) := -(Spring (Item, D) * Get (U, D));
         end if;
         if not El.Helpers.Is_Finite (Rct (Rct'First + D)) then
            return El.Overflow;
         end if;
      end loop;
      return (Success, 0, 0);
   end Recover;
   function Check_Imposed
     (Item      : Truss;
      Strain    : Real_Array;
      Presc     : Real_Array;
      W, U, Rct : Real_Array) return Error;
   function Check_Imposed
     (Item      : Truss;
      Strain    : Real_Array;
      Presc     : Real_Array;
      W, U, Rct : Real_Array) return Error
   is
      Checked : constant Error := Modl.Check (Item);
      N_Dofs  : constant Natural := Modl.Dofs (Item);
   begin
      if Checked.Kind /= Success then
         return Checked;
      elsif Strain'Length /= Item.Bars'Length then
         return El.Invalid ("strain", "must hold one value per bar");
      end if;
      for X of Strain loop
         if not El.Helpers.Is_Finite (X) then
            return El.Finite ("strain", X);
         end if;
      end loop;
      if Presc'Length /= N_Dofs then
         return El.Invalid ("prescribed", "must hold one value per dof");
      end if;
      for X of Presc loop
         if not El.Helpers.Is_Finite (X) then
            return El.Finite ("prescribed", X);
         end if;
      end loop;
      for D in 0 .. N_Dofs - 1 loop
         if Presc (Presc'First + D) /= Zero and then not Fixed (Item, D) then
            return El.Invalid ("prescribed", "requires fixed components");
         end if;
      end loop;
      declare
         F : constant Error := Modl.Check_Slices (N_Dofs, W, U, Rct);
      begin
         return F;
      end;
   end Check_Imposed;
   function Solve_Free
     (Item   : Truss;
      Strain : Real_Array;
      Presc  : Real_Array;
      Nf     : Natural;
      W, U   : in out Real_Array) return Error;
   function Solve_Free
     (Item   : Truss;
      Strain : Real_Array;
      Presc  : Real_Array;
      Nf     : Natural;
      W, U   : in out Real_Array) return Error
   is
      N_Dofs : constant Natural := Modl.Dofs (Item);
      Mat    : Real_Array renames W (W'First .. W'First + Nf * Nf - 1);
      Rhs    : Real_Array renames
        W (W'First + Nf * Nf .. W'First + Nf * Nf + Nf - 1);
      E      : constant Error := Assemble (Item, Strain, Presc, Mat, Rhs);
   begin
      if E.Kind /= Success then
         return E;
      end if;
      declare
         F : constant Error := Lin.Ldlt_Solve (Mat, Rhs);
      begin
         if F.Kind = Unstable then
            for D in 0 .. N_Dofs - 1 loop
               if Free (Item, D) = F.Dof then
                  return (Unstable, 0, 0, D);
               end if;
            end loop;
            return (Unstable, 0, 0, N_Dofs);
         elsif F.Kind /= Success then
            return F;
         end if;
      end;
      for D in 0 .. N_Dofs - 1 loop
         declare
            A : constant Integer := Free (Item, D);
            V : constant Real :=
              (if A < 0 then Get (Presc, D) else Rhs (Rhs'First + A));
         begin
            U (U'First + D) := V;
            if not El.Helpers.Is_Finite (V) then
               return El.Overflow;
            end if;
         end;
      end loop;
      return (Success, 0, 0);
   end Solve_Free;
   function Truss_Solve_Imposed
     (Item      : Truss;
      Strain    : Real_Array;
      Presc     : Real_Array;
      W, U, Rct : in out Real_Array) return Error
   is
      Checked : constant Error :=
        Check_Imposed (Item, Strain, Presc, W, U, Rct);
      Nf      : Natural := 0;
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      for D in 0 .. Modl.Dofs (Item) - 1 loop
         if not Fixed (Item, D) then
            Nf := Nf + 1;
         end if;
      end loop;
      declare
         E : constant Error := Solve_Free (Item, Strain, Presc, Nf, W, U);
      begin
         if E.Kind /= Success then
            return E;
         end if;
      end;
      return Recover (Item, Strain, U, Rct);
   end Truss_Solve_Imposed;
   procedure Probe_Goto is
   begin
      goto Done;
      <<Done>>
      null;
   end Probe_Goto;
   function Truss_Solve
     (Item : Truss; W, U, Rct : in out Real_Array) return Error
   is
      Checked : constant Error := Modl.Check (Item);
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      declare
         Strain : constant Real_Array (1 .. Item.Bars'Length) :=
           [others => Zero];
         Presc  : constant Real_Array (1 .. Modl.Dofs (Item)) :=
           [others => Zero];
      begin
         return Truss_Solve_Imposed (Item, Strain, Presc, W, U, Rct);
      end;
   end Truss_Solve;
end Ricemath_Frame.Trusses;
