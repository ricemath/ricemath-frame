package body Ricemath_Frame.Diagram is
   function Fail3 (F : Error) return Forces_Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));
   function Fail2 (F : Error) return Deflection_Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));
   function Finite_Vector (Name : String; V : N.Vector_6) return Error;
   function Pack3 (V : N.Vector_3) return Forces_Results.Result;
   function Pack2 (V : N.Vector_2) return Deflection_Results.Result;
   function Hermite_Part (D : N.Vector_6; L, X : Real) return Real;
   function Finite_Vector (Name : String; V : N.Vector_6) return Error is
   begin
      for X of V loop
         if El.Finite (Name, X).Kind /= Success then
            return El.Finite (Name, X);
         end if;
      end loop;
      return (Success, 0, 0);
   end Finite_Vector;
   function Bad_X (X, L : Real) return Boolean
   is (not El.Helpers.Is_Finite (X) or else X < N.Zero or else X > L);
   function X_Error return Error
   is (El.Invalid ("x", "must be finite and between 0 and l"));
   function Pack3 (V : N.Vector_3) return Forces_Results.Result is
   begin
      for X of V loop
         if not El.Helpers.Is_Finite (X) then
            return Fail3 (El.Overflow);
         end if;
      end loop;
      return (Success, 0, 0, V);
   end Pack3;
   function Pack2 (V : N.Vector_2) return Deflection_Results.Result is
   begin
      for X of V loop
         if not El.Helpers.Is_Finite (X) then
            return Fail2 (El.Overflow);
         end if;
      end loop;
      return (Success, 0, 0, V);
   end Pack2;
   function Section_Forces
     (Q : N.Vector_6; W, Nl, L, X : Real) return Forces_Results.Result
   is
      F : constant Error :=
        (if Finite_Vector ("q", Q).Kind /= Success
         then Finite_Vector ("q", Q)
         elsif El.Finite ("w", W).Kind /= Success
         then El.Finite ("w", W)
         elsif El.Finite ("n", Nl).Kind /= Success
         then El.Finite ("n", Nl)
         elsif El.Positive_Value ("l", L).Kind /= Success
         then El.Positive_Value ("l", L)
         elsif Bad_X (X, L)
         then X_Error
         else (Success, 0, 0));
   begin
      if F.Kind /= Success then
         return Fail3 (F);
      end if;
      return
        Pack3
          ([-(Q (0) + Nl * X),
            Q (1) + W * X,
            X * (Q (1) + W * X / N.Two) - Q (2)]);
   end Section_Forces;
   function Hermite_Part (D : N.Vector_6; L, X : Real) return Real is
      Xi  : constant Real := X / L;
      Eta : constant Real := (L - X) / L;
      N1  : constant Real := Eta * Eta * (N.One + N.Two * Xi);
      N2  : constant Real := L * (Xi * (Eta * Eta));
      N3  : constant Real := Xi * Xi * (Real (Long_Float'(3.0)) - N.Two * Xi);
      N4  : constant Real := -(L * (Xi * Xi * Eta));
   begin
      return N1 * D (1) + N2 * D (2) + N3 * D (4) + N4 * D (5);
   end Hermite_Part;
   function Section_Deflection
     (D : N.Vector_6; E, I, W, L, X : Real) return Deflection_Results.Result
   is
      F : constant Error :=
        (if Finite_Vector ("d", D).Kind /= Success
         then Finite_Vector ("d", D)
         elsif El.Positive_Value ("e", E).Kind /= Success
         then El.Positive_Value ("e", E)
         elsif El.Positive_Value ("i", I).Kind /= Success
         then El.Positive_Value ("i", I)
         elsif El.Finite ("w", W).Kind /= Success
         then El.Finite ("w", W)
         elsif El.Positive_Value ("l", L).Kind /= Success
         then El.Positive_Value ("l", L)
         elsif Bad_X (X, L)
         then X_Error
         else (Success, 0, 0));
   begin
      if F.Kind /= Success then
         return Fail2 (F);
      end if;
      declare
         Xi   : constant Real := X / L;
         Eta  : constant Real := (L - X) / L;
         U    : constant Real := D (0) * Eta + D (3) * Xi;
         T    : constant Real := X * (L - X);
         Part : constant Real :=
           W / (Real (Long_Float'(24.0)) * E) / I * (T * T);
      begin
         return Pack2 ([U, Hermite_Part (D, L, X) + Part]);
      end;
   end Section_Deflection;
   function Section_Forces_Point
     (Q : N.Vector_6; P, A, L, X : Real) return Forces_Results.Result
   is
      R  : Real := N.Zero;
      Mw : Real := N.Zero;
   begin
      if Finite_Vector ("q", Q).Kind /= Success then
         return Fail3 (Finite_Vector ("q", Q));
      elsif El.Finite ("p", P).Kind /= Success then
         return Fail3 (El.Finite ("p", P));
      elsif not El.Helpers.Is_Finite (A) or else A < N.Zero then
         return Fail3 (El.Invalid ("a", "must be finite and not negative"));
      elsif not El.Helpers.Is_Finite (L) or else L <= N.Zero or else L < A then
         return
           Fail3
             (El.Invalid
                ("l", "must be finite, positive and not less than a"));
      elsif Bad_X (X, L) then
         return Fail3 (X_Error);
      end if;
      if X > A then
         R := P;
         Mw := P * (X - A);
      end if;
      return Pack3 ([-Q (0), Q (1) + R, X * Q (1) - Q (2) + Mw]);
   end Section_Forces_Point;
   function Linear_Error
     (Q : N.Vector_6; W1, W2, A, B, L, X : Real) return Error
   is (if Finite_Vector ("q", Q).Kind /= Success
       then Finite_Vector ("q", Q)
       elsif El.Finite ("w1", W1).Kind /= Success
       then El.Finite ("w1", W1)
       elsif El.Finite ("w2", W2).Kind /= Success
       then El.Finite ("w2", W2)
       elsif not El.Helpers.Is_Finite (A) or else A < N.Zero
       then El.Invalid ("a", "must be finite and not negative")
       elsif not El.Helpers.Is_Finite (B) or else B <= A
       then El.Invalid ("b", "must be finite and greater than a")
       elsif not El.Helpers.Is_Finite (L) or else L <= N.Zero or else L < B
       then El.Invalid ("l", "must be finite, positive and not less than b")
       elsif Bad_X (X, L)
       then X_Error
       else (Success, 0, 0));
   function Section_Forces_Linear
     (Q : N.Vector_6; W1, W2, A, B, L, X : Real) return Forces_Results.Result
   is
      F : constant Error := Linear_Error (Q, W1, W2, A, B, L, X);
   begin
      if F.Kind /= Success then
         return Fail3 (F);
      end if;
      declare
         T  : constant Real :=
           (if X <= A then N.Zero elsif X < B then X - A else B - A);
         Wx : constant Real := W1 + (W2 - W1) * T / (B - A);
         R  : constant Real := T * (W1 + Wx) / N.Two;
         Mw : constant Real :=
           T
           * T
           * (N.Two * W1 + Wx)
           / Real (Long_Float'(6.0))
           + (X - A - T) * R;
      begin
         return Pack3 ([-Q (0), Q (1) + R, X * Q (1) - Q (2) + Mw]);
      end;
   end Section_Forces_Linear;
   function Section_Forces_Couple
     (Q : N.Vector_6; M, A, L, X : Real) return Forces_Results.Result is
   begin
      if Finite_Vector ("q", Q).Kind /= Success then
         return Fail3 (Finite_Vector ("q", Q));
      elsif El.Finite ("m", M).Kind /= Success then
         return Fail3 (El.Finite ("m", M));
      elsif El.Positive_Value ("l", L).Kind /= Success then
         return Fail3 (El.Positive_Value ("l", L));
      elsif not El.Helpers.Is_Finite (A) or else A < N.Zero or else A > L then
         return Fail3 (El.Invalid ("a", "must be finite and between 0 and l"));
      end if;
      declare
         V : Forces_Results.Result := Section_Forces (Q, N.Zero, N.Zero, L, X);
      begin
         if V.Kind /= Success then
            return V;
         end if;
         if X > A then
            V.Value (2) := V.Value (2) - M;
         end if;
         return Pack3 (V.Value);
      end;
   end Section_Forces_Couple;
   function Base_Error (D : N.Vector_6; E, I : Real) return Error
   is (if Finite_Vector ("d", D).Kind /= Success
       then Finite_Vector ("d", D)
       elsif El.Positive_Value ("e", E).Kind /= Success
       then El.Positive_Value ("e", E)
       else El.Positive_Value ("i", I));
   function Moment_Integral (Q : N.Vector_6; X : Real) return Real
   is (X * X * (-Q (2) / N.Two + Q (1) * X / Real (Long_Float'(6.0))));
   function Past (X, A : Real) return Real
   is (if X > A then X - A else N.Zero);
   function Add_Part
     (Base : Deflection_Results.Result; Part, E, I : Real)
      return Deflection_Results.Result
   is (Pack2 ([Base.Value (0), Base.Value (1) + Part / E / I]));
   function Section_Deflection_Point
     (D : N.Vector_6; E, I, P, A, L, X : Real) return Deflection_Results.Result
   is
      B : constant Error := Base_Error (D, E, I);
   begin
      if B.Kind /= Success then
         return Fail2 (B);
      end if;
      declare
         Q : constant Fe.Results.Result := Fe.Fef_Point (P, A, L);
      begin
         if Q.Kind /= Success then
            return Fail2 (Q.Fault);
         end if;
         declare
            V : constant Deflection_Results.Result :=
              Section_Deflection (D, E, I, N.Zero, L, X);
            Z : constant Real := Past (X, A);
         begin
            if V.Kind /= Success or else not (X > N.Zero and then X < L) then
               return (if V.Kind /= Success then V else Pack2 (V.Value));
            end if;
            return
              Add_Part
                (V,
                 Moment_Integral (Q.Value, X)
                 + P * Z * Z * Z / Real (Long_Float'(6.0)),
                 E,
                 I);
         end;
      end;
   end Section_Deflection_Point;
   function Section_Deflection_Couple
     (D : N.Vector_6; E, I, M, A, L, X : Real) return Deflection_Results.Result
   is
      B : constant Error := Base_Error (D, E, I);
   begin
      if B.Kind /= Success then
         return Fail2 (B);
      end if;
      declare
         Q : constant Fe.Results.Result := Fe.Fef_Couple (M, A, L);
      begin
         if Q.Kind /= Success then
            return Fail2 (Q.Fault);
         end if;
         declare
            V : constant Deflection_Results.Result :=
              Section_Deflection (D, E, I, N.Zero, L, X);
            Z : constant Real := Past (X, A);
         begin
            if V.Kind /= Success or else not (X > N.Zero and then X < L) then
               return (if V.Kind /= Success then V else Pack2 (V.Value));
            end if;
            return
              Add_Part
                (V, Moment_Integral (Q.Value, X) - M * Z * Z / N.Two, E, I);
         end;
      end;
   end Section_Deflection_Couple;
   function Section_Deflection_Linear
     (D : N.Vector_6; E, I : Real; Load : N.Linear_Load; L, X : Real)
      return Deflection_Results.Result
   is
      B : constant Error := Base_Error (D, E, I);
   begin
      if B.Kind /= Success then
         return Fail2 (B);
      end if;
      declare
         Q : constant Vr.Results.Result :=
           Vr.Fef_Linear (Load.W1, Load.W2, Load.A, Load.B, L);
      begin
         if Q.Kind /= Success then
            return Fail2 (Q.Fault);
         end if;
         declare
            V     : constant Deflection_Results.Result :=
              Section_Deflection (D, E, I, N.Zero, L, X);
            Za    : constant Real := Past (X, Load.A);
            Zb    : constant Real := Past (X, Load.B);
            Slope : constant Real := (Load.W2 - Load.W1) / (Load.B - Load.A);
            C24   : constant Real := Real (Long_Float'(24.0));
            C120  : constant Real := Real (Long_Float'(120.0));
         begin
            if V.Kind /= Success or else not (X > N.Zero and then X < L) then
               return (if V.Kind /= Success then V else Pack2 (V.Value));
            end if;
            return
              Add_Part
                (V,
                 Moment_Integral (Q.Value, X)
                 + (Za
                    * Za
                    * Za
                    * Za
                    * (Load.W1 / C24 + Slope * Za / C120)
                    - Zb * Zb * Zb * Zb * (Load.W2 / C24 + Slope * Zb / C120)),
                 E,
                 I);
         end;
      end;
   end Section_Deflection_Linear;
end Ricemath_Frame.Diagram;
