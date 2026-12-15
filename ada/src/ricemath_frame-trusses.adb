with Ricemath_Frame.Model;

package body Ricemath_Frame.Trusses is
   use N;
   package Modl is new Model (Real, N);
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
end Ricemath_Frame.Trusses;
