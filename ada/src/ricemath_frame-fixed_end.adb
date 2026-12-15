package body Ricemath_Frame.Fixed_End
  with SPARK_Mode => Off
is
   function C (C64 : Long_Float) return Real
   is (Real (C64));
   function Failure (F : Error) return Results.Result;
   function Failure (F : Error) return Results.Result is
   begin
      return R : Results.Result (F.Kind, F.Name_Length, F.Reason_Length) do
         R.Fault := F;
      end return;
   end Failure;
   type Four is array (0 .. 3) of Real;
   function Shape (Xi, Eta, L : Real) return Four
   is ([Eta * Eta * (1.0 + 2.0 * Xi),
        L * (Xi * (Eta * Eta)),
        Xi * Xi * (C (3.0) - 2.0 * Xi),
        -(L * (Xi * Xi * Eta))]);
   function Check
     (Name : String; Load, A, L : Real; Position : Boolean := True)
      return Error;
   function Check
     (Name : String; Load, A, L : Real; Position : Boolean := True)
      return Error
   is
      F  : constant Error := E.Finite (Name, Load);
      Fl : constant Error := E.Positive_Value ("l", L);
   begin
      if F.Kind /= Success then
         return F;
      end if;
      if Fl.Kind /= Success then
         return Fl;
      end if;
      if Position
        and then (not E.Helpers.Is_Finite (A) or else A < 0.0 or else A > L)
      then
         return E.Invalid ("a", "must be finite and between 0 and l");
      end if;
      return (Success, 0, 0);
   end Check;
   function Pack (V1, M1, V2, M2 : Real) return Results.Result;
   function Pack (V1, M1, V2, M2 : Real) return Results.Result is
      V : constant N.Vector_6 := [0.0, V1, M1, 0.0, V2, M2];
   begin
      for X of V loop
         if not E.Helpers.Is_Finite (X) then
            return (No_Value, 0, 42, E.Overflow);
         end if;
      end loop;
      return (Success, 0, 0, V);
   end Pack;
   function Fef_Uniform (W, L : Real) return Results.Result is
      F : constant Error := Check ("w", W, 0.0, L, False);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      declare
         Wl : constant Real := W * L;
         V  : constant Real := -Wl / 2.0;
         M  : constant Real := Wl * L / C (12.0);
      begin
         return Pack (V, -M, V, M);
      end;
   end Fef_Uniform;
   function Fef_Partial_Uniform (W, A, B, L : Real) return Results.Result is
      F   : constant Error := Check ("w", W, A, L);
      C06 : constant Long_Float := 0.6;
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      if not E.Helpers.Is_Finite (B) or else B <= A or else B > L then
         declare
            Fb : constant Error :=
              E.Invalid ("b", "must be finite with a < b <= l");
         begin
            return Failure (Fb);
         end;
      end if;
      declare
         Half  : constant Real := (B - A) / 2.0;
         Mid   : constant Real := A + Half;
         R     : constant Real := E.Helpers.Sqrt (Real (C06)) * Half;
         Outer : constant Real :=
           Real (Long_Float'(5.0)) / Real (Long_Float'(9.0));
         Inner : constant Real :=
           Real (Long_Float'(8.0)) / Real (Long_Float'(9.0));
         Xs    : constant array (0 .. 2) of Real := [Mid - R, Mid, Mid + R];
         Ws    : constant array (0 .. 2) of Real := [Outer, Inner, Outer];
         Acc   : Four := [others => 0.0];
      begin
         for J in Xs'Range loop
            declare
               Sh : constant Four := Shape (Xs (J) / L, (L - Xs (J)) / L, L);
            begin
               for K in Acc'Range loop
                  Acc (K) := Acc (K) + Ws (J) * (W * Sh (K));
               end loop;
            end;
         end loop;
         for V of Acc loop
            V := Half * V;
         end loop;
         return Pack (-Acc (0), -Acc (1), -Acc (2), -Acc (3));
      end;
   end Fef_Partial_Uniform;
   function Fef_Point (P, A, L : Real) return Results.Result is
      F : constant Error := Check ("p", P, A, L);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      declare
         S : constant Four := Shape (A / L, (L - A) / L, L);
      begin
         return Pack (-(P * S (0)), -(P * S (1)), -(P * S (2)), -(P * S (3)));
      end;
   end Fef_Point;
   function Fef_Couple (M, A, L : Real) return Results.Result is
      F : constant Error := Check ("m", M, A, L);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      declare
         Xi  : constant Real := A / L;
         Eta : constant Real := (L - A) / L;
         D1  : constant Real := -(C (6.0) * (Xi * Eta)) / L;
         D2  : constant Real := Eta * (((L - 2.0 * A) - A) / L);
         D3  : constant Real := C (6.0) * (Xi * Eta) / L;
         D4  : constant Real := Xi * (((2.0 * A - L) + (A - L)) / L);
      begin
         return Pack (-(M * D1), -(M * D2), -(M * D3), -(M * D4));
      end;
   end Fef_Couple;
end Ricemath_Frame.Fixed_End;
