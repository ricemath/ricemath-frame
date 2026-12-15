package body Ricemath_Frame.Releases
  with SPARK_Mode => Off
is
   --  Float arithmetic retains the Rust operation order.
   use type N.Release;
   use El;
   function Failure (F : Error) return Vector_Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));
   function Checked (V : N.Vector_6) return Vector_Result
   is (if (for all X of V => El.Helpers.Is_Finite (X))
       then (Success, 0, 0, V)
       else Failure (El.Overflow));
   function Section (E, A, I, L : Real; K1, K2 : Real := 0.0) return Error
   is (if El.Section (E, A, I).Kind /= Success
       then El.Section (E, A, I)
       elsif El.Positive_Value ("l", L).Kind /= Success
       then El.Positive_Value ("l", L)
       elsif not El.Helpers.Is_Finite (K1) or else K1 < 0.0
       then El.Invalid ("k1", "must be finite and nonnegative")
       elsif not El.Helpers.Is_Finite (K2) or else K2 < 0.0
       then El.Invalid ("k2", "must be finite and nonnegative")
       else (Success, 0, 0));
   procedure Condense (K : in out El.Matrix_6; R : Natural);
   procedure Condense (K : in out El.Matrix_6; R : Natural) is
      Old : constant El.Matrix_6 := K;
   begin
      for X in 0 .. 5 loop
         for Y in 0 .. 5 loop
            K (X, Y) :=
              (if X = R or Y = R
               then 0.0
               else Old (X, Y) - Old (X, R) * (Old (R, Y) / Old (R, R)));
         end loop;
      end loop;
   end Condense;
   function Released_Local_Stiffness
     (E, A, I, L : Real; Ends : N.Release) return Matrix_Result
   is
      F : constant Error := Section (E, A, I, L);
      K : El.Matrix_6;
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      K := El.Local_Matrix (El.Parts (E, A, I, L));
      if Ends in N.Start | N.Both then
         Condense (K, 2);
      end if;
      if Ends in N.End_Release | N.Both then
         Condense (K, 5);
      end if;
      return Checked (K);
   end Released_Local_Stiffness;
   function Released_Fixed_End
     (L : Real; Fef : N.Vector_6; Ends : N.Release) return Vector_Result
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
      for R in 2 .. 5 loop
         if (R = 2 and Ends in N.Start | N.Both)
           or (R = 5 and Ends in N.End_Release | N.Both)
         then
            declare
               H     : constant Real := Real (Long_Float'(3.0)) / (2.0 * L);
               Ratio : constant N.Vector_6 :=
                 (if R = 2
                  then [0.0, H, 1.0, 0.0, -H, 0.5]
                  elsif Ends = N.Both
                  then [0.0, 1.0 / L, 0.0, 0.0, -(1.0 / L), 1.0]
                  else [0.0, H, 0.5, 0.0, -H, 1.0]);
               Fr    : constant Real := V (R);
            begin
               for J in V'Range loop
                  V (J) := V (J) - Ratio (J) * Fr;
               end loop;
               V (R) := 0.0;
            end;
         end if;
      end loop;
      return Checked (V);
   end Released_Fixed_End;
   function Inverse (Base, K1, K2 : Real) return N.Vector_3;
   function Inverse (Base, K1, K2 : Real) return N.Vector_3 is
      H : constant Real := 2.0 * Base;
      A : constant Real := 2.0 * H + K1;
      D : constant Real := 2.0 * H + K2;
      T : constant Real := 1.0 - (H / A) * (H / D);
   begin
      return [(1.0 / A) / T, -((H / A) / D) / T, (1.0 / D) / T];
   end Inverse;
   function Dot
     (Inv : N.Vector_3; X, Y : Real; Tail : Boolean := False) return Real
   is (if Tail then Inv (1) * X + Inv (2) * Y else Inv (0) * X + Inv (1) * Y);
   function Spring_Local_Stiffness
     (E, A, I, L, K1, K2 : Real) return Matrix_Result
   is
      F      : constant Error := Section (E, A, I, L, K1, K2);
      Inv    : N.Vector_3;
      Old, K : El.Matrix_6;
      B, D   : Natural;
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      Inv := Inverse (E * (I / L), K1, K2);
      Old := El.Local_Matrix (El.Parts (E, A, I, L));
      K := Old;
      for X in 0 .. 5 loop
         for Y in 0 .. 5 loop
            B := Natural'Min (X, Y);
            D := Natural'Max (X, Y);
            K (X, Y) :=
              Old (X, Y)
              - (Old (B, 2)
                 * Dot (Inv, Old (D, 2), Old (D, 5))
                 + Old (B, 5) * Dot (Inv, Old (D, 2), Old (D, 5), True));
         end loop;
      end loop;
      return Checked (K);
   end Spring_Local_Stiffness;
   function Spring_Fixed_End
     (E, I, L, K1, K2 : Real; Fef : N.Vector_6) return Vector_Result
   is
      F     : constant Error := Section (E, 1.0, I, L, K1, K2);
      Inv   : N.Vector_3;
      K     : El.Matrix_6;
      U, V  : Real;
      Out_F : N.Vector_6 := Fef;
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      if (for some X of Fef => not El.Helpers.Is_Finite (X)) then
         return Failure (El.Invalid ("fef", "must be finite"));
      end if;
      Inv := Inverse (E * (I / L), K1, K2);
      U := Dot (Inv, Fef (2), Fef (5));
      V := Dot (Inv, Fef (2), Fef (5), True);
      K := El.Local_Matrix (El.Parts (E, 1.0, I, L));
      for J in Out_F'Range loop
         Out_F (J) := Out_F (J) - (K (J, 2) * U + K (J, 5) * V);
      end loop;
      return Checked (Out_F);
   end Spring_Fixed_End;
end Ricemath_Frame.Releases;
