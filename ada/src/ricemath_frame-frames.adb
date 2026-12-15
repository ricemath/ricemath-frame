with Ricemath_Frame.Releases;
with Ricemath_Frame.Model;
with Ricemath_Frame.Linalg;

package body Ricemath_Frame.Frames is
   use N;
   package Rel is new Releases (Real, N);
   package El renames Rel.El;
   package Modl is new Model (Real, N);
   package Lin is new Linalg (Real, N);
   use El.Helpers;
   type Dof_Array is array (0 .. 5) of Natural;
   type Member_Parts is record
      C, S : Real;
      K    : El.Matrix_6;
      Fef  : Vector_6;
      Ds   : Dof_Array;
   end record;
   function Get (A : Real_Array; J : Natural) return Real
   is (if J < A'Length then A (A'First + J) else Zero);
   function Fixed (Item : Frame; D : Natural) return Boolean
   is (for some S of Item.Supports.all =>
         S.Node = D / 3 and then S.Fix (D mod 3));
   function Spring (Item : Frame; D : Natural) return Real;
   function Spring (Item : Frame; D : Natural) return Real is
      K : Real := Zero;
   begin
      for S of Item.Supports.all loop
         if S.Node = D / 3 then
            K := K + S.Spring (D mod 3);
         end if;
      end loop;
      return K;
   end Spring;
   function Free (Item : Frame; D : Natural) return Integer;
   function Free (Item : Frame; D : Natural) return Integer is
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
   function Rotate (V : Vector_6; C, S : Real) return Vector_6
   is ([C * V (0) + S * V (1),
        C * V (1) - S * V (0),
        V (2),
        C * V (3) + S * V (4),
        C * V (4) - S * V (3),
        V (5)]);
   function Values (V : Vector_6) return Error
   is (if (for all X of V => Is_Finite (X))
       then (Success, 0, 0)
       else El.Overflow);
   function Parts
     (Item : Frame; J : Natural; P : out Member_Parts) return Error;
   function Parts
     (Item : Frame; J : Natural; P : out Member_Parts) return Error
   is
      M : constant Member := Item.Members (Item.Members'First + J);
      D : constant El.Directions.Result :=
        El.Direction
          (Item.Nodes (Item.Nodes'First + M.Start),
           Item.Nodes (Item.Nodes'First + M.Finish));
   begin
      if D.Kind /= Success then
         return D.Fault;
      end if;
      P.C := D.Value (0);
      P.S := D.Value (1);
      P.Ds :=
        [3 * M.Start,
         3 * M.Start + 1,
         3 * M.Start + 2,
         3 * M.Finish,
         3 * M.Finish + 1,
         3 * M.Finish + 2];
      declare
         K : constant Rel.Matrix_Result :=
           Rel.Released_Local_Stiffness
             (M.E, M.Area, M.Inertia, D.Value (2), M.End_Releases);
      begin
         if K.Kind /= Success then
            return K.Fault;
         end if;
         P.K := K.Value;
      end;
      P.Fef := [others => Zero];
      for L of Item.Member_Loads.all loop
         if L.Member_Index = J then
            for R in 0 .. 5 loop
               P.Fef (R) := P.Fef (R) + L.Fef (R);
            end loop;
         end if;
      end loop;
      if Values (P.Fef).Kind /= Success then
         return El.Overflow;
      end if;
      declare
         V : constant Rel.Vector_Result :=
           Rel.Released_Fixed_End (D.Value (2), P.Fef, M.End_Releases);
      begin
         if V.Kind /= Success then
            return V.Fault;
         end if;
         P.Fef := V.Value;
      end;
      return (Success, 0, 0);
   end Parts;
   function Product (K : El.Matrix_6; V : Vector_6) return Vector_6;
   function Product (K : El.Matrix_6; V : Vector_6) return Vector_6 is
      Q : Vector_6 := [others => Zero];
   begin
      for R in 0 .. 5 loop
         for J in 0 .. 5 loop
            Q (R) := Q (R) + K (R, J) * V (J);
         end loop;
      end loop;
      return Q;
   end Product;
   function Vector (P : Member_Parts; U : Real_Array) return Vector_6
   is ([Get (U, P.Ds (0)),
        Get (U, P.Ds (1)),
        Get (U, P.Ds (2)),
        Get (U, P.Ds (3)),
        Get (U, P.Ds (4)),
        Get (U, P.Ds (5))]);
   function Forces (P : Member_Parts; U : Real_Array) return Vector_6;
   function Forces (P : Member_Parts; U : Real_Array) return Vector_6 is
      Q : Vector_6 := Product (P.K, Rotate (Vector (P, U), P.C, P.S));
   begin
      for R in 0 .. 5 loop
         Q (R) := Q (R) + P.Fef (R);
      end loop;
      return Q;
   end Forces;
   function Global (P : Member_Parts) return El.Matrix_6;
   function Global (P : Member_Parts) return El.Matrix_6 is
      T      : El.Matrix_6 := [others => [others => Zero]];
      Kt, Kg : El.Matrix_6 := [others => [others => Zero]];
   begin
      for B in 0 .. 1 loop
         T (3 * B, 3 * B) := P.C;
         T (3 * B, 3 * B + 1) := P.S;
         T (3 * B + 1, 3 * B) := -P.S;
         T (3 * B + 1, 3 * B + 1) := P.C;
         T (3 * B + 2, 3 * B + 2) := One;
      end loop;
      for R in 0 .. 5 loop
         for C in 0 .. 5 loop
            for J in 0 .. 5 loop
               Kt (R, C) := Kt (R, C) + P.K (R, J) * T (J, C);
            end loop;
         end loop;
      end loop;
      for R in 0 .. 5 loop
         for C in 0 .. 5 loop
            for J in 0 .. 5 loop
               Kg (R, C) := Kg (R, C) + T (J, R) * Kt (J, C);
            end loop;
         end loop;
      end loop;
      return Kg;
   end Global;
   function Response
     (Item    : Frame;
      J       : Natural;
      Ax, U   : Real_Array;
      Recover : Boolean;
      P       : out Member_Parts;
      Kg      : out El.Matrix_6;
      Q       : out Vector_6) return Error;
   function Response
     (Item    : Frame;
      J       : Natural;
      Ax, U   : Real_Array;
      Recover : Boolean;
      P       : out Member_Parts;
      Kg      : out El.Matrix_6;
      Q       : out Vector_6) return Error
   is
      E : constant Error := Parts (Item, J, P);
      M : constant Member := Item.Members (Item.Members'First + J);
      A : constant Vector_2 := Item.Nodes (Item.Nodes'First + M.Start);
      B : constant Vector_2 := Item.Nodes (Item.Nodes'First + M.Finish);
   begin
      if E.Kind /= Success then
         return E;
      end if;
      if Recover then
         Q := Forces (P, U);
         if Values (Q).Kind /= Success then
            return El.Overflow;
         end if;
      else
         Q := P.Fef;
      end if;
      Q := Rotate (Q, P.C, -P.S);
      Kg := Global (P);
      if not Recover and M.End_Releases = Neither then
         declare
            K : constant El.Matrix_6_Results.Result :=
              El.Frame_Global_Stiffness (M.E, M.Area, M.Inertia, A, B);
         begin
            if K.Kind /= Success then
               return K.Fault;
            end if;
            Kg := K.Value;
         end;
      end if;
      if Get (Ax, J) /= Zero then
         declare
            G : constant El.Matrix_6_Results.Result :=
              El.Frame_Global_Geometric_Stiffness (Get (Ax, J), A, B);
         begin
            if G.Kind /= Success then
               return G.Fault;
            end if;
            if Recover then
               declare
                  V : constant Vector_6 := Product (G.Value, Vector (P, U));
               begin
                  for R in 0 .. 5 loop
                     Q (R) := Q (R) + V (R);
                  end loop;
               end;
            else
               for R in 0 .. 5 loop
                  for C in 0 .. 5 loop
                     Kg (R, C) := Kg (R, C) + G.Value (R, C);
                  end loop;
               end loop;
            end if;
         end;
      end if;
      return (Success, 0, 0);
   end Response;
   function Tail
     (Item     : Frame;
      U        : Real_Array;
      Recover  : Boolean;
      Mat, Rhs : in out Real_Array) return Error;
   function Tail
     (Item     : Frame;
      U        : Real_Array;
      Recover  : Boolean;
      Mat, Rhs : in out Real_Array) return Error is
   begin
      for L of Item.Loads.all loop
         for J in 0 .. 2 loop
            declare
               D : constant Natural := 3 * L.Node + J;
               A : constant Integer := Free (Item, D);
            begin
               if Recover and A < 0 then
                  Rhs (Rhs'First + D) := Rhs (Rhs'First + D) + (-L.Force (J));
               elsif not Recover and A >= 0 then
                  Rhs (Rhs'First + A) := Rhs (Rhs'First + A) + L.Force (J);
               end if;
            end;
         end loop;
      end loop;
      for D in 0 .. Integer (Modl.Dofs (Item)) - 1 loop
         declare
            A : constant Integer := Free (Item, D);
         begin
            if A >= 0 then
               if Recover then
                  Rhs (Rhs'First + D) := -(Spring (Item, D) * Get (U, D));
               else
                  Mat (Mat'First + A * Rhs'Length + A) :=
                    Mat (Mat'First + A * Rhs'Length + A) + Spring (Item, D);
               end if;
            end if;
            if Recover and then not Is_Finite (Rhs (Rhs'First + D)) then
               return El.Overflow;
            end if;
         end;
      end loop;
      return (Success, 0, 0);
   end Tail;
   function Contribute
     (Item      : Frame;
      Ax, Pr, U : Real_Array;
      Recover   : Boolean;
      Mat, Rhs  : in out Real_Array) return Error;
   function Contribute
     (Item      : Frame;
      Ax, Pr, U : Real_Array;
      Recover   : Boolean;
      Mat, Rhs  : in out Real_Array) return Error
   is
      P  : Member_Parts;
      Kg : El.Matrix_6;
      Q  : Vector_6;
   begin
      Mat := [others => Zero];
      Rhs := [others => Zero];
      for J in 0 .. Integer (Item.Members'Length) - 1 loop
         declare
            E : constant Error := Response (Item, J, Ax, U, Recover, P, Kg, Q);
         begin
            if E.Kind /= Success then
               return E;
            end if;
         end;
         for R in 0 .. 5 loop
            declare
               D : constant Natural := P.Ds (R);
               A : constant Integer := Free (Item, D);
            begin
               if Recover and A < 0 then
                  Rhs (Rhs'First + D) := Rhs (Rhs'First + D) + Q (R);
               elsif not Recover and A >= 0 then
                  Rhs (Rhs'First + A) := Rhs (Rhs'First + A) + (-Q (R));
                  for C in 0 .. 5 loop
                     declare
                        B  : constant Integer := Free (Item, P.Ds (C));
                        Id : constant Natural :=
                          Mat'First + A * Rhs'Length + Natural'Max (B, 0);
                     begin
                        if B >= 0 then
                           Mat (Id) := Mat (Id) + Kg (R, C);
                        elsif Get (Pr, P.Ds (C)) /= Zero then
                           Rhs (Rhs'First + A) :=
                             Rhs (Rhs'First + A)
                             + (-(Kg (R, C) * Get (Pr, P.Ds (C))));
                        end if;
                     end;
                  end loop;
               end if;
            end;
         end loop;
      end loop;
      return Tail (Item, U, Recover, Mat, Rhs);
   end Contribute;
   function Solve
     (Item         : Frame;
      Ax, Pr       : Real_Array;
      W, U, Rct    : in out Real_Array;
      Change, Norm : out Real) return Error;
   function Solve
     (Item         : Frame;
      Ax, Pr       : Real_Array;
      W, U, Rct    : in out Real_Array;
      Change, Norm : out Real) return Error
   is
      Nf : Natural := 0;
   begin
      Change := Zero;
      Norm := Zero;
      for D in 0 .. Integer (U'Length) - 1 loop
         if not Fixed (Item, D) then
            Nf := Nf + 1;
         end if;
      end loop;
      declare
         Mat : Real_Array renames W (W'First .. W'First + Nf * Nf - 1);
         Rhs : Real_Array renames
           W (W'First + Nf * Nf .. W'First + Nf * Nf + Nf - 1);
         E   : constant Error :=
           Contribute (Item, Ax, Pr, [], False, Mat, Rhs);
      begin
         if E.Kind /= Success then
            return E;
         end if;
         declare
            F : constant Error := Lin.Ldlt_Solve (Mat, Rhs);
         begin
            if F.Kind = Unstable then
               for D in 0 .. Integer (U'Length) - 1 loop
                  if Free (Item, D) = F.Dof then
                     return (Unstable, 0, 0, D);
                  end if;
               end loop;
            elsif F.Kind /= Success then
               return F;
            end if;
         end;
         for D in 0 .. Integer (U'Length) - 1 loop
            declare
               A : constant Integer := Free (Item, D);
               V : constant Real :=
                 (if A < 0 then Get (Pr, D) else Rhs (Rhs'First + A));
            begin
               if abs (V - U (U'First + D)) > Change then
                  Change := abs (V - U (U'First + D));
               end if;
               if abs V > Norm then
                  Norm := abs V;
               end if;
               U (U'First + D) := V;
               if not Is_Finite (V) then
                  return El.Overflow;
               end if;
            end;
         end loop;
      end;
      declare
         Empty : Real_Array (1 .. 0);
      begin
         return Contribute (Item, Ax, [], U, True, Empty, Rct);
      end;
   end Solve;
   function Member_End_Forces
     (Item : Frame; U : Real_Array; Output : out Force_Array) return Error
   is
      E : constant Error := Modl.Check (Item);
      P : Member_Parts;
   begin
      if E.Kind /= Success then
         return E;
      end if;
      if U'Length /= Modl.Dofs (Item) then
         return
           El.Invalid ("disp", "must hold one value per degree of freedom");
      end if;
      if Output'Length /= Item.Members'Length then
         return El.Invalid ("out", "must hold one vector per member");
      end if;
      for J in 0 .. Integer (Output'Length) - 1 loop
         declare
            F : constant Error := Parts (Item, J, P);
            Q : Vector_6;
         begin
            if F.Kind /= Success then
               return F;
            end if;
            Q := Forces (P, U);
            if Values (Q).Kind /= Success then
               return El.Overflow;
            end if;
            Output (Output'First + J) := Q;
         end;
      end loop;
      return (Success, 0, 0);
   end Member_End_Forces;
   function Inputs
     (Item             : Frame;
      Extra, W, U, Rct : Real_Array;
      Mode             : Natural;
      Max_Iter         : Natural := 1;
      Tol              : Real := One) return Error;
   function Inputs
     (Item             : Frame;
      Extra, W, U, Rct : Real_Array;
      Mode             : Natural;
      Max_Iter         : Natural := 1;
      Tol              : Real := One) return Error is
   begin
      for Stage in 0 .. 6 loop
         declare
            E : constant Error :=
              (case Stage is
                 when 0      => Modl.Check (Item),
                 when 1      =>
                   (if Mode = 3 and Max_Iter = 0
                    then El.Invalid ("max_iter", "must be at least one")
                    else (Success, 0, 0)),
                 when 2      =>
                   (if Mode = 3
                    then El.Positive_Value ("tol", Tol)
                    else (Success, 0, 0)),
                 when 3      =>
                   (if Mode in 1 | 3 and Extra'Length /= Item.Members'Length
                    then
                      El.Invalid
                        ("axial", "must hold one finite value per member")
                    elsif Mode = 2 and Extra'Length /= Modl.Dofs (Item)
                    then
                      El.Invalid ("prescribed", "must hold one value per dof")
                    else (Success, 0, 0)),
                 when 4      =>
                   (if (for some X of Extra => not Is_Finite (X))
                    then
                      El.Invalid
                        ((if Mode = 2 then "prescribed" else "axial"),
                         "must be finite")
                    else (Success, 0, 0)),
                 when 5      =>
                   (if Mode = 2
                      and then (for some D in
                                  0 .. Integer (Extra'Length) - 1 =>
                                  Get (Extra, D) /= Zero
                                  and then not Fixed (Item, D))
                    then El.Invalid ("prescribed", "requires fixed components")
                    else (Success, 0, 0)),
                 when others =>
                   Modl.Check_Slices (Modl.Dofs (Item), W, U, Rct));
         begin
            if E.Kind /= Success then
               return E;
            end if;
         end;
      end loop;
      return (Success, 0, 0);
   end Inputs;
   function Frame_Solve_P_Delta
     (Item          : Frame;
      Max_Iter      : Natural;
      Tol           : Real;
      Ax, W, U, Rct : in out Real_Array;
      Iterations    : out Natural) return Error
   is
      E            : constant Error :=
        Inputs (Item, Ax, W, U, Rct, 3, Max_Iter, Tol);
      Change, Norm : Real;
      P            : Member_Parts;
   begin
      Iterations := 0;
      if E.Kind /= Success then
         return E;
      end if;
      Ax := [others => Zero];
      U := [others => Zero];
      for Iteration in 1 .. Max_Iter loop
         declare
            F : constant Error :=
              Solve (Item, Ax, [], W, U, Rct, Change, Norm);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         for J in 0 .. Integer (Ax'Length) - 1 loop
            declare
               F : constant Error := Parts (Item, J, P);
            begin
               if F.Kind /= Success then
                  return F;
               end if;
            end;
            declare
               Q : constant Vector_6 := Forces (P, U);
            begin
               if Values (Q).Kind /= Success then
                  return El.Overflow;
               end if;
               Ax (Ax'First + J) := Q (3) * Half - Q (0) * Half;
               if not Is_Finite (Ax (Ax'First + J)) then
                  return El.Overflow;
               end if;
            end;
         end loop;
         if Change / Tol <= Norm then
            Iterations := Iteration;
            return (Success, 0, 0);
         end if;
      end loop;
      return (No_Value, 0, 34, "P-Delta iteration did not converge");
   end Frame_Solve_P_Delta;
   function Run
     (Item      : Frame;
      Extra     : Real_Array;
      Mode      : Natural;
      W, U, Rct : in out Real_Array) return Error;
   function Run
     (Item      : Frame;
      Extra     : Real_Array;
      Mode      : Natural;
      W, U, Rct : in out Real_Array) return Error
   is
      E            : constant Error := Inputs (Item, Extra, W, U, Rct, Mode);
      Change, Norm : Real;
   begin
      if E.Kind /= Success then
         return E;
      end if;
      return
        Solve
          (Item,
           (if Mode = 1 then Extra else []),
           (if Mode = 2 and then (for some X of Extra => X /= Zero)
            then Extra
            else []),
           W,
           U,
           Rct,
           Change,
           Norm);
   end Run;
   function Frame_Solve
     (Item : Frame; W, U, Rct : in out Real_Array) return Error
   is (Run (Item, [], 0, W, U, Rct));
   function Frame_Solve_With_Axial
     (Item : Frame; Ax : Real_Array; W, U, Rct : in out Real_Array)
      return Error
   is (Run (Item, Ax, 1, W, U, Rct));
   function Frame_Solve_Prescribed
     (Item : Frame; Pr : Real_Array; W, U, Rct : in out Real_Array)
      return Error
   is (Run (Item, Pr, 2, W, U, Rct));
end Ricemath_Frame.Frames;
