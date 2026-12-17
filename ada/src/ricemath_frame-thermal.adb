with Ricemath_Frame.Element;

package body Ricemath_Frame.Thermal is
   package El is new Element (Real, N);
   function Failure (F : Error) return Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));
   function Fef_Thermal
     (E, A, I, Alpha, Dt, Dt_Grad, Depth : Real) return Results.Result
   is
      Section : constant Error := El.Section (E, A, I);
   begin
      if Section.Kind /= Success then
         return Failure (Section);
      elsif El.Finite ("alpha", Alpha).Kind /= Success then
         return Failure (El.Finite ("alpha", Alpha));
      elsif El.Finite ("dt", Dt).Kind /= Success then
         return Failure (El.Finite ("dt", Dt));
      elsif El.Finite ("dt_grad", Dt_Grad).Kind /= Success then
         return Failure (El.Finite ("dt_grad", Dt_Grad));
      elsif El.Positive_Value ("depth", Depth).Kind /= Success then
         return Failure (El.Positive_Value ("depth", Depth));
      end if;
      declare
         Nn : constant Real := E * A * (Alpha * Dt);
         Mm : constant Real := E * I * (Alpha * Dt_Grad / Depth);
      begin
         if not El.Helpers.Is_Finite (Nn) or not El.Helpers.Is_Finite (Mm) then
            return Failure (El.Overflow);
         end if;
         return (Success, 0, 0, [Nn, N.Zero, -Mm, -Nn, N.Zero, Mm]);
      end;
   end Fef_Thermal;
end Ricemath_Frame.Thermal;
