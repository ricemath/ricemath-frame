package body Ricemath_Frame.Element
  with SPARK_Mode => Off
is
   function C (C64 : Long_Float) return Real
   is (Real (C64));
   function Failure (F : Error) return Matrix_6_Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));
   function Failure_4 (F : Error) return Matrix_4_Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));
   function Invalid (Name, Reason : String) return Error
   is ((Invalid_Input, Name'Length, Reason'Length, Name, Reason));
   function Overflow return Error
   is ((No_Value, 0, 42, "a result is not a finite value of the type"));
   function Finite (Name : String; X : Real) return Error
   is (if Helpers.Is_Finite (X)
       then (Success, 0, 0)
       else Invalid (Name, "must be finite"));
   function Positive_Value (Name : String; X : Real) return Error
   is (if Helpers.Is_Finite (X) and then X > 0.0
       then (Success, 0, 0)
       else Invalid (Name, "must be finite and greater than 0"));
   function Parts (E, A, I, L : Real) return Parts_Array is
      Axial : constant Real := E * (A / L);
      F1    : constant Real := E * (I / L);
      F2    : constant Real := F1 / L;
      F3    : constant Real := F2 / L;
   begin
      return [Axial, C (12.0) * F3, C (6.0) * F2, C (4.0) * F1, 2.0 * F1];
   end Parts;
   function Local_Matrix (P : Parts_Array) return Matrix_6
   is ([[P (0), 0.0, 0.0, -P (0), 0.0, 0.0],
        [0.0, P (1), P (2), 0.0, -P (1), P (2)],
        [0.0, P (2), P (3), 0.0, -P (2), P (4)],
        [-P (0), 0.0, 0.0, P (0), 0.0, 0.0],
        [0.0, -P (1), -P (2), 0.0, P (1), -P (2)],
        [0.0, P (2), P (4), 0.0, -P (2), P (3)]]);
   function Global_Matrix (Xx, Xy, Yy, Sg, Cg, H, H2 : Real) return Matrix_6
   is ([[Xx, Xy, -Sg, -Xx, -Xy, -Sg],
        [Xy, Yy, Cg, -Xy, -Yy, Cg],
        [-Sg, Cg, H, Sg, -Cg, H2],
        [-Xx, -Xy, Sg, Xx, Xy, Sg],
        [-Xy, -Yy, -Cg, Xy, Yy, -Cg],
        [-Sg, Cg, H2, Sg, -Cg, H]]);
   function Checked (K : Matrix_6) return Matrix_6_Results.Result
   is (if (for all V of K => Helpers.Is_Finite (V))
       then (Success, 0, 0, K)
       else (No_Value, 0, 42, Overflow));
   function Section (E, A, I : Real) return Error
   is (if Positive_Value ("e", E).Kind /= Success
       then Positive_Value ("e", E)
       elsif Positive_Value ("a", A).Kind /= Success
       then Positive_Value ("a", A)
       else Positive_Value ("i", I));
   function Direction (Start, Finish : N.Vector_2) return Directions.Result is
      Dx, Dy, L : Real;
   begin
      if (for some V of Start => not Helpers.Is_Finite (V)) then
         return (Invalid_Input, 5, 14, Invalid ("start", "must be finite"));
      end if;
      if (for some V of Finish => not Helpers.Is_Finite (V)) then
         return (Invalid_Input, 3, 14, Invalid ("end", "must be finite"));
      end if;
      Dx := Finish (0) - Start (0);
      Dy := Finish (1) - Start (1);
      L := Helpers.Hypot (Dx, Dy);
      if not (L > 0.0) then
         return
           (Invalid_Input, 3, 22, Invalid ("end", "must differ from start"));
      end if;
      return (Success, 0, 0, [Dx / L, Dy / L, L]);
   end Direction;
   function Geometric_Parts (Force, L : Real) return Parts_Array;
   function Geometric_Parts (Force, L : Real) return Parts_Array is
      Base : constant Real := Force / C (30.0);
      H2   : constant Real := -(L * Base);
   begin
      return [0.0, C (36.0) * (Base / L), C (3.0) * Base, -C (4.0) * H2, H2];
   end Geometric_Parts;
   function Shear_Section (A, A_Shear, I : Real) return Error
   is (if Positive_Value ("a", A).Kind /= Success
       then Positive_Value ("a", A)
       elsif Positive_Value ("a_shear", A_Shear).Kind /= Success
       then Positive_Value ("a_shear", A_Shear)
       else Positive_Value ("i", I));
   function Shear_Parts (E, G, A, A_Shear, I, L : Real) return Parts_Array;
   function Shear_Parts (E, G, A, A_Shear, I, L : Real) return Parts_Array is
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
   function Material
     (E, G, A, A_Shear, I, Force : Real; Geometric, Shear : Boolean)
      return Error
   is (if Geometric
       then Finite ("n", Force)
       elsif not Shear
       then Section (E, A, I)
       elsif Positive_Value ("e", E).Kind /= Success
       then Positive_Value ("e", E)
       elsif Positive_Value ("g", G).Kind /= Success
       then Positive_Value ("g", G)
       else Shear_Section (A, A_Shear, I));
   function Build
     (E, A, I, Force, L : Real;
      Start, Finish     : N.Vector_2;
      Geometric, Global : Boolean;
      Shear             : Boolean := False;
      G                 : Real := 1.0;
      A_Shear           : Real := 1.0) return Matrix_6_Results.Result
   is
      F : constant Error :=
        Material (E, G, A, A_Shear, I, Force, Geometric, Shear);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      declare
         Fl : constant Error := Positive_Value ("l", L);
         D  : constant Directions.Result :=
           (if Global
            then Direction (Start, Finish)
            elsif Fl.Kind /= Success
            then (Invalid_Input, Fl.Name_Length, Fl.Reason_Length, Fl)
            else (Success, 0, 0, [1.0, 0.0, L]));
      begin
         if D.Kind /= Success then
            return Failure (D.Fault);
         end if;
         if Geometric
           and then Global
           and then (for some V of D.Value => not Helpers.Is_Finite (V))
         then
            return (No_Value, 0, 42, Overflow);
         end if;
         declare
            P : constant Parts_Array :=
              (if Geometric
               then Geometric_Parts (Force, D.Value (2))
               elsif Shear
               then Shear_Parts (E, G, A, A_Shear, I, D.Value (2))
               else Parts (E, A, I, D.Value (2)));
            C : constant Real := D.Value (0);
            S : constant Real := D.Value (1);
         begin
            if not Global then
               return Checked (Local_Matrix (P));
            end if;
            if Geometric
              and then (for some V of P => not Helpers.Is_Finite (V))
            then
               return (No_Value, 0, 42, Overflow);
            end if;
            return
              Checked
                (Global_Matrix
                   ((if Geometric
                     then S * S * P (1)
                     else C * C * P (0) + S * S * P (1)),
                    (if Geometric
                     then -(C * S * P (1))
                     else C * S * (P (0) - P (1))),
                    (if Geometric
                     then C * C * P (1)
                     else S * S * P (0) + C * C * P (1)),
                    S * P (2),
                    C * P (2),
                    P (3),
                    P (4)));
         end;
      end;
   end Build;
   function Frame_Local_Stiffness
     (E, A, I, L : Real) return Matrix_6_Results.Result
   is (Build (E, A, I, 0.0, L, [0.0, 0.0], [0.0, 0.0], False, False));
   function Frame_Local_Geometric_Stiffness
     (Force, L : Real) return Matrix_6_Results.Result
   is (Build (0.0, 0.0, 0.0, Force, L, [0.0, 0.0], [0.0, 0.0], True, False));
   function Frame_Global_Stiffness
     (E, A, I : Real; Start, Finish : N.Vector_2)
      return Matrix_6_Results.Result
   is (Build (E, A, I, 0.0, 1.0, Start, Finish, False, True));
   function Frame_Global_Geometric_Stiffness
     (Force : Real; Start, Finish : N.Vector_2) return Matrix_6_Results.Result
   is (Build (0.0, 0.0, 0.0, Force, 1.0, Start, Finish, True, True));
   function Truss_Global_Stiffness
     (E, A : Real; Start, Finish : N.Vector_2) return Matrix_4_Results.Result
   is
      F : constant Error := Section (E, A, 1.0);
   begin
      if F.Kind /= Success then
         return Failure_4 (F);
      end if;
      declare
         D : constant Directions.Result := Direction (Start, Finish);
      begin
         if D.Kind /= Success then
            return Failure_4 (D.Fault);
         end if;
         declare
            C  : constant Real := D.Value (0);
            S  : constant Real := D.Value (1);
            P  : constant Real := E * (A / D.Value (2));
            Xx : constant Real := P * (C * C);
            Xy : constant Real := P * (C * S);
            Yy : constant Real := P * (S * S);
            K  : constant Matrix_4 :=
              [[Xx, Xy, -Xx, -Xy],
               [Xy, Yy, -Xy, -Yy],
               [-Xx, -Xy, Xx, Xy],
               [-Xy, -Yy, Xy, Yy]];
         begin
            return
              (if (for all V of K => Helpers.Is_Finite (V))
               then (Success, 0, 0, K)
               else (No_Value, 0, 42, Overflow));
         end;
      end;
   end Truss_Global_Stiffness;
end Ricemath_Frame.Element;
