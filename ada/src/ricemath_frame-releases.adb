package body Ricemath_Frame.Releases
  with SPARK_Mode => Off
is
   --  Float arithmetic retains the Rust operation order.
   use type N.Release;
   function C (C64 : Long_Float) return Real
   is (Real (C64));
   function Failure (F : Error) return El.Matrix_6_Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));
   function Failure (F : Error) return Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));
   function Checked (K : El.Matrix_6) return El.Matrix_6_Results.Result
   is (if (for all V of K => El.Helpers.Is_Finite (V))
       then (Success, 0, 0, K)
       else Failure (El.Overflow));
   function Checked (V : N.Vector_6) return Results.Result
   is (if (for all X of V => El.Helpers.Is_Finite (X))
       then (Success, 0, 0, V)
       else Failure (El.Overflow));
   function Section (E, A, I, L : Real) return Error
   is (if El.Positive_Value ("e", E).Kind /= Success
       then El.Positive_Value ("e", E)
       elsif El.Positive_Value ("a", A).Kind /= Success
       then El.Positive_Value ("a", A)
       elsif El.Positive_Value ("i", I).Kind /= Success
       then El.Positive_Value ("i", I)
       else El.Positive_Value ("l", L));
   procedure Condense (K : in out El.Matrix_6; R : Natural);
   procedure Condense (K : in out El.Matrix_6; R : Natural) is
      Old : constant El.Matrix_6 := K;
   begin
      for X in 0 .. 5 loop
         for Y in 0 .. 5 loop
            K (X, Y) := Old (X, Y) - Old (X, R) * (Old (R, Y) / Old (R, R));
            if X = R or Y = R then
               K (X, Y) := 0.0;
            end if;
         end loop;
      end loop;
   end Condense;
   function Released_Local_Stiffness
     (E, A, I, L : Real; Ends : N.Release) return El.Matrix_6_Results.Result
   is
      F : constant Error := Section (E, A, I, L);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      declare
         K : El.Matrix_6 := El.Local_Matrix (El.Parts (E, A, I, L));
      begin
         if Ends in N.Start | N.Both then
            Condense (K, 2);
         end if;
         if Ends in N.End_Release | N.Both then
            Condense (K, 5);
         end if;
         return Checked (K);
      end;
   end Released_Local_Stiffness;
   function Released_Fixed_End
     (L : Real; Fef : N.Vector_6; Ends : N.Release) return Results.Result
   is
      F : constant Error := El.Positive_Value ("l", L);
      V : N.Vector_6 := Fef;
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      if (for some X of Fef => not El.Helpers.Is_Finite (X)) then
         return Failure (El.Invalid ("fef", "must be finite"));
      end if;
      declare
         H     : constant Real := C (3.0) / (2.0 * L);
         Inv   : constant Real := 1.0 / L;
         Ratio : N.Vector_6;
         Fr    : Real;
      begin
         if Ends in N.Start | N.Both then
            Ratio := [0.0, H, 1.0, 0.0, -H, 0.5];
            Fr := V (2);
            for J in V'Range loop
               V (J) := V (J) - Ratio (J) * Fr;
            end loop;
            V (2) := 0.0;
         end if;
         if Ends in N.End_Release | N.Both then
            Ratio :=
              (if Ends = N.Both
               then [0.0, Inv, 0.0, 0.0, -Inv, 1.0]
               else [0.0, H, 0.5, 0.0, -H, 1.0]);
            Fr := V (5);
            for J in V'Range loop
               V (J) := V (J) - Ratio (J) * Fr;
            end loop;
            V (5) := 0.0;
         end if;
         return Checked (V);
      end;
   end Released_Fixed_End;
   function Shear_Check (E, G, A, A_Shear, I : Real) return Error
   is (if El.Positive_Value ("e", E).Kind /= Success
       then El.Positive_Value ("e", E)
       elsif El.Positive_Value ("g", G).Kind /= Success
       then El.Positive_Value ("g", G)
       elsif El.Positive_Value ("a", A).Kind /= Success
       then El.Positive_Value ("a", A)
       elsif El.Positive_Value ("a_shear", A_Shear).Kind /= Success
       then El.Positive_Value ("a_shear", A_Shear)
       else El.Positive_Value ("i", I));
   function Shear_Parts (E, G, A, A_Shear, I, L : Real) return El.Parts_Array;
   function Shear_Parts (E, G, A, A_Shear, I, L : Real) return El.Parts_Array
   is
      Axial : constant Real := E * (A / L);
      Phi   : constant Real := (C (12.0) * E * I / G) / A_Shear / L / L;
      D     : constant Real := 1.0 / (1.0 + Phi);
      Ei    : constant Real := E * (I / L);
   begin
      return
        [Axial,
         C (12.0) * Ei / L / L * D,
         C (6.0) * Ei / L * D,
         (C (4.0) + Phi) * Ei * D,
         (2.0 - Phi) * Ei * D];
   end Shear_Parts;
   function Timoshenko_Local_Stiffness
     (E, G, A, A_Shear, I, L : Real) return El.Matrix_6_Results.Result
   is
      F : constant Error := Shear_Check (E, G, A, A_Shear, I);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      if El.Positive_Value ("l", L).Kind /= Success then
         return Failure (El.Positive_Value ("l", L));
      end if;
      return Checked (El.Local_Matrix (Shear_Parts (E, G, A, A_Shear, I, L)));
   end Timoshenko_Local_Stiffness;
   function Timoshenko_Global_Stiffness
     (E, G, A, A_Shear, I : Real; Start, Finish : N.Vector_2)
      return El.Matrix_6_Results.Result
   is
      F : constant Error := Shear_Check (E, G, A, A_Shear, I);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      declare
         Dir : constant El.Directions.Result := El.Direction (Start, Finish);
      begin
         if Dir.Kind /= Success then
            return Failure (Dir.Fault);
         end if;
         declare
            P  : constant El.Parts_Array :=
              Shear_Parts (E, G, A, A_Shear, I, Dir.Value (2));
            Cc : constant Real := Dir.Value (0);
            S  : constant Real := Dir.Value (1);
            Xx : constant Real := Cc * Cc * P (0) + S * S * P (1);
            Xy : constant Real := (Cc * S) * (P (0) - P (1));
            Yy : constant Real := S * S * P (0) + Cc * Cc * P (1);
            Sg : constant Real := S * P (2);
            Cg : constant Real := Cc * P (2);
            H  : constant Real := P (3);
            H2 : constant Real := P (4);
         begin
            return
              Checked
                ([[Xx, Xy, -Sg, -Xx, -Xy, -Sg],
                  [Xy, Yy, Cg, -Xy, -Yy, Cg],
                  [-Sg, Cg, H, Sg, -Cg, H2],
                  [-Xx, -Xy, Sg, Xx, Xy, Sg],
                  [-Xy, -Yy, -Cg, Xy, Yy, -Cg],
                  [-Sg, Cg, H2, Sg, -Cg, H]]);
         end;
      end;
   end Timoshenko_Global_Stiffness;
   function Springs (K1, K2 : Real) return Error
   is (if not El.Helpers.Is_Finite (K1) or else K1 < 0.0
       then El.Invalid ("k1", "must be finite and nonnegative")
       elsif not El.Helpers.Is_Finite (K2) or else K2 < 0.0
       then El.Invalid ("k2", "must be finite and nonnegative")
       else (Success, 0, 0));
   function Inverse (Base, K1, K2 : Real) return N.Vector_3;
   function Inverse (Base, K1, K2 : Real) return N.Vector_3 is
      H : constant Real := 2.0 * Base;
      A : constant Real := 2.0 * H + K1;
      D : constant Real := 2.0 * H + K2;
      T : constant Real := 1.0 - (H / A) * (H / D);
   begin
      return [(1.0 / A) / T, -((H / A) / D) / T, (1.0 / D) / T];
   end Inverse;
   function Spring_Local_Stiffness
     (E, A, I, L, K1, K2 : Real) return El.Matrix_6_Results.Result
   is
      F : constant Error := Section (E, A, I, L);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      if Springs (K1, K2).Kind /= Success then
         return Failure (Springs (K1, K2));
      end if;
      declare
         Inv  : constant N.Vector_3 := Inverse (E * (I / L), K1, K2);
         Old  : constant El.Matrix_6 :=
           El.Local_Matrix (El.Parts (E, A, I, L));
         K    : El.Matrix_6 := Old;
         B, D : Natural;
      begin
         for X in 0 .. 5 loop
            for Y in 0 .. 5 loop
               B := Natural'Min (X, Y);
               D := Natural'Max (X, Y);
               K (X, Y) :=
                 Old (X, Y)
                 - (Old (B, 2)
                    * (Inv (0) * Old (D, 2) + Inv (1) * Old (D, 5))
                    + Old (B, 5)
                      * (Inv (1) * Old (D, 2) + Inv (2) * Old (D, 5)));
            end loop;
         end loop;
         return Checked (K);
      end;
   end Spring_Local_Stiffness;
   function Spring_Fixed_End
     (E, I, L, K1, K2 : Real; Fef : N.Vector_6) return Results.Result
   is
      F : constant Error := Section (E, 1.0, I, L);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      if Springs (K1, K2).Kind /= Success then
         return Failure (Springs (K1, K2));
      end if;
      if (for some X of Fef => not El.Helpers.Is_Finite (X)) then
         return Failure (El.Invalid ("fef", "must be finite"));
      end if;
      declare
         Inv   : constant N.Vector_3 := Inverse (E * (I / L), K1, K2);
         U     : constant Real := Inv (0) * Fef (2) + Inv (1) * Fef (5);
         V     : constant Real := Inv (1) * Fef (2) + Inv (2) * Fef (5);
         K     : constant El.Matrix_6 :=
           El.Local_Matrix (El.Parts (E, 1.0, I, L));
         Out_F : N.Vector_6 := Fef;
      begin
         for J in Out_F'Range loop
            Out_F (J) := Out_F (J) - (K (J, 2) * U + K (J, 5) * V);
         end loop;
         return Checked (Out_F);
      end;
   end Spring_Fixed_End;
end Ricemath_Frame.Releases;
