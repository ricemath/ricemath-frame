package body Ricemath_Frame.Element
  with SPARK_Mode => Off
is
   function C (C64 : Long_Float) return Real
   is (Real (C64));
   function Failure (F : Error) return Matrix_6_Results.Result;
   function Failure (F : Error) return Matrix_6_Results.Result is
   begin
      return
         R : Matrix_6_Results.Result (F.Kind, F.Name_Length, F.Reason_Length)
      do
         R.Fault := F;
      end return;
   end Failure;
   function Failure_4 (F : Error) return Matrix_4_Results.Result;
   function Failure_4 (F : Error) return Matrix_4_Results.Result is
   begin
      return
         R : Matrix_4_Results.Result (F.Kind, F.Name_Length, F.Reason_Length)
      do
         R.Fault := F;
      end return;
   end Failure_4;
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
   type Parts_Array is array (0 .. 4) of Real;
   function Parts (E, A, I, L : Real) return Parts_Array;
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
   function Checked (K : Matrix_6) return Matrix_6_Results.Result;
   function Checked (K : Matrix_6) return Matrix_6_Results.Result is
   begin
      for V of K loop
         if not Helpers.Is_Finite (V) then
            return (No_Value, 0, 42, Overflow);
         end if;
      end loop;
      return (Success, 0, 0, K);
   end Checked;
   function Section (E, A, I : Real) return Error;
   function Section (E, A, I : Real) return Error is
      Fe : constant Error := Positive_Value ("e", E);
      Fa : constant Error := Positive_Value ("a", A);
   begin
      if Fe.Kind /= Success then
         return Fe;
      end if;
      if Fa.Kind /= Success then
         return Fa;
      end if;
      return Positive_Value ("i", I);
   end Section;
   package Directions is new Value_Results (N.Vector_3);
   function Direction (Start, Finish : N.Vector_2) return Directions.Result;
   function Direction (Start, Finish : N.Vector_2) return Directions.Result is
      Dx, Dy, L : Real;
   begin
      for V of Start loop
         if not Helpers.Is_Finite (V) then
            return (Invalid_Input, 5, 14, Invalid ("start", "must be finite"));
         end if;
      end loop;
      for V of Finish loop
         if not Helpers.Is_Finite (V) then
            return (Invalid_Input, 3, 14, Invalid ("end", "must be finite"));
         end if;
      end loop;
      Dx := Finish (0) - Start (0);
      Dy := Finish (1) - Start (1);
      L := Helpers.Hypot (Dx, Dy);
      if not (L > 0.0) then
         return
           (Invalid_Input, 3, 22, Invalid ("end", "must differ from start"));
      end if;
      return (Success, 0, 0, [Dx / L, Dy / L, L]);
   end Direction;
   function Frame_Local_Stiffness
     (E, A, I, L : Real) return Matrix_6_Results.Result
   is
      F  : constant Error := Section (E, A, I);
      Fl : constant Error := Positive_Value ("l", L);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      if Fl.Kind /= Success then
         return Failure (Fl);
      end if;
      return Checked (Local_Matrix (Parts (E, A, I, L)));
   end Frame_Local_Stiffness;
   function Frame_Global_Stiffness
     (E, A, I : Real; Start, Finish : N.Vector_2)
      return Matrix_6_Results.Result
   is
      F : constant Error := Section (E, A, I);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      declare
         D : constant Directions.Result := Direction (Start, Finish);
      begin
         if D.Kind /= Success then
            return Failure (D.Fault);
         end if;
         declare
            C  : constant Real := D.Value (0);
            S  : constant Real := D.Value (1);
            P  : constant Parts_Array := Parts (E, A, I, D.Value (2));
            Cc : constant Real := C * C;
            Ss : constant Real := S * S;
            Cs : constant Real := C * S;
         begin
            return
              Checked
                (Global_Matrix
                   (Cc * P (0) + Ss * P (1),
                    Cs * (P (0) - P (1)),
                    Ss * P (0) + Cc * P (1),
                    S * P (2),
                    C * P (2),
                    P (3),
                    P (4)));
         end;
      end;
   end Frame_Global_Stiffness;
   function Truss_Global_Stiffness
     (E, A : Real; Start, Finish : N.Vector_2) return Matrix_4_Results.Result
   is
      Fe : constant Error := Positive_Value ("e", E);
      Fa : constant Error := Positive_Value ("a", A);
   begin
      if Fe.Kind /= Success then
         return Failure_4 (Fe);
      end if;
      if Fa.Kind /= Success then
         return Failure_4 (Fa);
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
            for V of K loop
               if not Helpers.Is_Finite (V) then
                  return (No_Value, 0, 42, Overflow);
               end if;
            end loop;
            return (Success, 0, 0, K);
         end;
      end;
   end Truss_Global_Stiffness;
   function Frame_Local_Geometric_Stiffness
     (Force, L : Real) return Matrix_6_Results.Result
   is
      F   : constant Error := Finite ("n", Force);
      Fl  : constant Error := Positive_Value ("l", L);
      C30 : constant Long_Float := 30.0;
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      if Fl.Kind /= Success then
         return Failure (Fl);
      end if;
      declare
         Base : constant Real := Force / Real (C30);
         H2   : constant Real := -(L * Base);
      begin
         return
           Checked
             (Local_Matrix
                ([0.0,
                  C (36.0) * (Base / L),
                  C (3.0) * Base,
                  -C (4.0) * H2,
                  H2]));
      end;
   end Frame_Local_Geometric_Stiffness;
   function Frame_Global_Geometric_Stiffness
     (Force : Real; Start, Finish : N.Vector_2) return Matrix_6_Results.Result
   is
      F : constant Error := Finite ("n", Force);
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      declare
         D : constant Directions.Result := Direction (Start, Finish);
      begin
         if D.Kind /= Success then
            return Failure (D.Fault);
         end if;
         for V of D.Value loop
            if not Helpers.Is_Finite (V) then
               return (No_Value, 0, 42, Overflow);
            end if;
         end loop;
         declare
            K : constant Matrix_6_Results.Result :=
              Frame_Local_Geometric_Stiffness (Force, D.Value (2));
            C : constant Real := D.Value (0);
            S : constant Real := D.Value (1);
         begin
            if K.Kind /= Success then
               return K;
            end if;
            return
              Checked
                (Global_Matrix
                   (S * S * K.Value (1, 1),
                    -(C * S * K.Value (1, 1)),
                    C * C * K.Value (1, 1),
                    S * K.Value (1, 2),
                    C * K.Value (1, 2),
                    K.Value (2, 2),
                    K.Value (2, 5)));
         end;
      end;
   end Frame_Global_Geometric_Stiffness;
end Ricemath_Frame.Element;
