with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Frame.Varying is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Failure (F : Error) return Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));
   type Four is array (0 .. 3) of Real;
   function Shapes (Xi, Eta, L : Real) return Four
   is ([Eta * Eta * (N.One + N.Two * Xi),
        L * (Xi * (Eta * Eta)),
        Xi * Xi * (Real (Long_Float'(3.0)) - N.Two * Xi),
        -(L * (Xi * Xi * Eta))]);
   function Pack (V : N.Vector_6) return Results.Result;
   function Check_Linear (W1, W2, A, B, L : Real) return Error;
   function Pack (V : N.Vector_6) return Results.Result is
   begin
      for X of V loop
         if not El.Helpers.Is_Finite (X) then
            return Failure (El.Overflow);
         end if;
      end loop;
      return (Success, 0, 0, V);
   end Pack;
   function Check_Linear (W1, W2, A, B, L : Real) return Error is
   begin
      if El.Finite ("w1", W1).Kind /= Success then
         return El.Finite ("w1", W1);
      elsif El.Finite ("w2", W2).Kind /= Success then
         return El.Finite ("w2", W2);
      elsif El.Positive_Value ("l", L).Kind /= Success then
         return El.Positive_Value ("l", L);
      elsif not El.Helpers.Is_Finite (A) or else A < N.Zero then
         return El.Invalid ("a", "must be finite and at least 0");
      elsif not El.Helpers.Is_Finite (B) or else not (A < B) or else B > L then
         return El.Invalid ("b", "must be finite, with a < b <= l");
      end if;
      return (Success, 0, 0);
   end Check_Linear;
   function Fef_Linear (W1, W2, A, B, L : Real) return Results.Result is
      F : constant Error := Check_Linear (W1, W2, A, B, L);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      declare
         Half   : constant Real := (B - A) / N.Two;
         Mid    : constant Real := A + Half;
         R0     : constant Real := Math.Sqrt (Real (Long_Float'(0.6)));
         Radius : constant Real := R0 * Half;
         Outer  : constant Real :=
           Real (Long_Float'(5.0)) / Real (Long_Float'(9.0));
         Inner  : constant Real :=
           Real (Long_Float'(8.0)) / Real (Long_Float'(9.0));
         Xs     : constant array (0 .. 2) of Real :=
           [Mid - Radius, Mid, Mid + Radius];
         Ws     : constant array (0 .. 2) of Real := [Outer, Inner, Outer];
         Ts     : constant array (0 .. 2) of Real := [-R0, N.Zero, R0];
         Acc    : Four := [others => N.Zero];
      begin
         for J in Xs'Range loop
            declare
               Load : constant Real :=
                 (W1 + W2) / N.Two + (W2 - W1) / N.Two * Ts (J);
               Sh   : constant Four :=
                 Shapes (Xs (J) / L, (L - Xs (J)) / L, L);
            begin
               for K in Acc'Range loop
                  Acc (K) := Acc (K) + Ws (J) * (Load * Sh (K));
               end loop;
            end;
         end loop;
         for V of Acc loop
            V := Half * V;
         end loop;
         return
           Pack ([N.Zero, -Acc (0), -Acc (1), N.Zero, -Acc (2), -Acc (3)]);
      end;
   end Fef_Linear;
   function Fef_Axial_Uniform (N_Load, L : Real) return Results.Result is
   begin
      if El.Finite ("n", N_Load).Kind /= Success then
         return Failure (El.Finite ("n", N_Load));
      elsif El.Positive_Value ("l", L).Kind /= Success then
         return Failure (El.Positive_Value ("l", L));
      end if;
      declare
         V : constant Real := -(N_Load * L) / N.Two;
      begin
         return Pack ([V, N.Zero, N.Zero, V, N.Zero, N.Zero]);
      end;
   end Fef_Axial_Uniform;
   function Fef_Axial_Point (P, A, L : Real) return Results.Result is
   begin
      if El.Finite ("p", P).Kind /= Success then
         return Failure (El.Finite ("p", P));
      elsif El.Positive_Value ("l", L).Kind /= Success then
         return Failure (El.Positive_Value ("l", L));
      elsif not El.Helpers.Is_Finite (A) or else A < N.Zero or else A > L then
         return Failure (El.Invalid ("a", "must be finite, with 0 <= a <= l"));
      end if;
      return
        Pack
          ([-(P * ((L - A) / L)),
            N.Zero,
            N.Zero,
            -(P * (A / L)),
            N.Zero,
            N.Zero]);
   end Fef_Axial_Point;
end Ricemath_Frame.Varying;
