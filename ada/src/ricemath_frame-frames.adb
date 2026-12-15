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
   function Get (A : Real_Array; J : Natural) return Real
   is (if J < A'Length then A (A'First + J) else Zero);
   function Fixed (Item : Frame; D : Natural) return Boolean
   is (for some S of Item.Supports.all =>
         S.Node = D / 3 and then S.Fix (D mod 3));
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
   function Vector (P : Member_Parts; U : Real_Array) return Vector_6
   is ([Get (U, P.Ds (0)),
        Get (U, P.Ds (1)),
        Get (U, P.Ds (2)),
        Get (U, P.Ds (3)),
        Get (U, P.Ds (4)),
        Get (U, P.Ds (5))]);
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
   function Stiffness
     (Item  : Frame;
      J     : Natural;
      P     : Member_Parts;
      Axial : Real_Array;
      Kg    : out El.Matrix_6) return Error;
   function Stiffness
     (Item  : Frame;
      J     : Natural;
      P     : Member_Parts;
      Axial : Real_Array;
      Kg    : out El.Matrix_6) return Error
   is
      M : constant Member := Item.Members (Item.Members'First + J);
      A : constant Vector_2 := Item.Nodes (Item.Nodes'First + M.Start);
      B : constant Vector_2 := Item.Nodes (Item.Nodes'First + M.Finish);
   begin
      if M.End_Releases = Neither then
         declare
            K : constant El.Matrix_6_Results.Result :=
              El.Frame_Global_Stiffness (M.E, M.Area, M.Inertia, A, B);
         begin
            if K.Kind /= Success then
               return K.Fault;
            end if;
            Kg := K.Value;
         end;
      else
         Kg := Global (P);
      end if;
      if Get (Axial, J) /= Zero then
         declare
            G : constant El.Matrix_6_Results.Result :=
              El.Frame_Global_Geometric_Stiffness (Get (Axial, J), A, B);
         begin
            if G.Kind /= Success then
               return G.Fault;
            end if;
            for R in 0 .. 5 loop
               for C in 0 .. 5 loop
                  Kg (R, C) := Kg (R, C) + G.Value (R, C);
               end loop;
            end loop;
         end;
      end if;
      return (Success, 0, 0);
   end Stiffness;
   function Assemble
     (Item              : Frame;
      Axial, Prescribed : Real_Array;
      Matrix, Rhs       : in out Real_Array) return Error;
   function Assemble
     (Item              : Frame;
      Axial, Prescribed : Real_Array;
      Matrix, Rhs       : in out Real_Array) return Error
   is
      P  : Member_Parts;
      Kg : El.Matrix_6;
   begin
      Matrix := [others => Zero];
      Rhs := [others => Zero];
      for J in 0 .. Integer (Item.Members'Length) - 1 loop
         declare
            E : constant Error := Parts (Item, J, P);
         begin
            if E.Kind /= Success then
               return E;
            end if;
         end;
         declare
            E : constant Error := Stiffness (Item, J, P, Axial, Kg);
            Q : constant Vector_6 := Rotate (P.Fef, P.C, -P.S);
         begin
            if E.Kind /= Success then
               return E;
            end if;
            for R in 0 .. 5 loop
               declare
                  A : constant Integer := Free (Item, P.Ds (R));
               begin
                  if A >= 0 then
                     Rhs (Rhs'First + A) := Rhs (Rhs'First + A) + (-Q (R));
                     for C in 0 .. 5 loop
                        declare
                           B  : constant Integer := Free (Item, P.Ds (C));
                           Id : constant Natural :=
                             Matrix'First
                             + A * Rhs'Length
                             + Natural'Max (B, 0);
                        begin
                           if B >= 0 then
                              Matrix (Id) := Matrix (Id) + Kg (R, C);
                           elsif Get (Prescribed, P.Ds (C)) /= Zero then
                              Rhs (Rhs'First + A) :=
                                Rhs (Rhs'First + A)
                                + (-(Kg (R, C) * Get (Prescribed, P.Ds (C))));
                           end if;
                        end;
                     end loop;
                  end if;
               end;
            end loop;
         end;
      end loop;
      for L of Item.Loads.all loop
         for J in 0 .. 2 loop
            declare
               A : constant Integer := Free (Item, 3 * L.Node + J);
            begin
               if A >= 0 then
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
               Matrix (Matrix'First + A * Rhs'Length + A) :=
                 Matrix (Matrix'First + A * Rhs'Length + A) + Spring (Item, D);
            end if;
         end;
      end loop;
      return (Success, 0, 0);
   end Assemble;
   function Reactions
     (Item : Frame; Axial, Disp : Real_Array; React : in out Real_Array)
      return Error;
   function Reactions
     (Item : Frame; Axial, Disp : Real_Array; React : in out Real_Array)
      return Error
   is
      P : Member_Parts;
   begin
      React := [others => Zero];
      for J in 0 .. Integer (Item.Members'Length) - 1 loop
         declare
            E : constant Error := Parts (Item, J, P);
         begin
            if E.Kind /= Success then
               return E;
            end if;
         end;
         declare
            Local : constant Vector_6 := Forces (P, Disp);
            Q     : Vector_6 := Rotate (Local, P.C, -P.S);
            M     : constant Member := Item.Members (Item.Members'First + J);
         begin
            if Values (Local).Kind /= Success then
               return El.Overflow;
            end if;
            if Get (Axial, J) /= Zero then
               declare
                  G : constant El.Matrix_6_Results.Result :=
                    El.Frame_Global_Geometric_Stiffness
                      (Get (Axial, J),
                       Item.Nodes (Item.Nodes'First + M.Start),
                       Item.Nodes (Item.Nodes'First + M.Finish));
               begin
                  if G.Kind /= Success then
                     return G.Fault;
                  end if;
                  declare
                     V : constant Vector_6 :=
                       Product (G.Value, Vector (P, Disp));
                  begin
                     for R in 0 .. 5 loop
                        Q (R) := Q (R) + V (R);
                     end loop;
                  end;
               end;
            end if;
            for R in 0 .. 5 loop
               if Fixed (Item, P.Ds (R)) then
                  React (React'First + P.Ds (R)) :=
                    React (React'First + P.Ds (R)) + Q (R);
               end if;
            end loop;
         end;
      end loop;
      for L of Item.Loads.all loop
         for J in 0 .. 2 loop
            if Fixed (Item, 3 * L.Node + J) then
               React (React'First + 3 * L.Node + J) :=
                 React (React'First + 3 * L.Node + J) + (-L.Force (J));
            end if;
         end loop;
      end loop;
      for D in 0 .. Integer (React'Length) - 1 loop
         if not Fixed (Item, D) then
            React (React'First + D) := -(Spring (Item, D) * Get (Disp, D));
         end if;
         if not Is_Finite (React (React'First + D)) then
            return El.Overflow;
         end if;
      end loop;
      return (Success, 0, 0);
   end Reactions;
   function Solve
     (Item              : Frame;
      Axial, Prescribed : Real_Array;
      Work, Disp, React : in out Real_Array;
      Change, Norm      : out Real) return Error;
   function Solve
     (Item              : Frame;
      Axial, Prescribed : Real_Array;
      Work, Disp, React : in out Real_Array;
      Change, Norm      : out Real) return Error
   is
      Nf : Natural := 0;
   begin
      Change := Zero;
      Norm := Zero;
      for D in 0 .. Integer (Disp'Length) - 1 loop
         if not Fixed (Item, D) then
            Nf := Nf + 1;
         end if;
      end loop;
      declare
         Matrix : Real_Array renames
           Work (Work'First .. Work'First + Nf * Nf - 1);
         Rhs    : Real_Array renames
           Work (Work'First + Nf * Nf .. Work'First + Nf * Nf + Nf - 1);
         E      : constant Error :=
           Assemble (Item, Axial, Prescribed, Matrix, Rhs);
      begin
         if E.Kind /= Success then
            return E;
         end if;
         declare
            F : constant Error := Lin.Ldlt_Solve (Matrix, Rhs);
         begin
            if F.Kind = Unstable then
               for D in 0 .. Integer (Disp'Length) - 1 loop
                  if Free (Item, D) = F.Dof then
                     return (Unstable, 0, 0, D);
                  end if;
               end loop;
            elsif F.Kind /= Success then
               return F;
            end if;
         end;
         for D in 0 .. Integer (Disp'Length) - 1 loop
            declare
               A : constant Integer := Free (Item, D);
               V : constant Real :=
                 (if A < 0 then Get (Prescribed, D) else Rhs (Rhs'First + A));
            begin
               if abs (V - Disp (Disp'First + D)) > Change then
                  Change := abs (V - Disp (Disp'First + D));
               end if;
               if abs V > Norm then
                  Norm := abs V;
               end if;
               Disp (Disp'First + D) := V;
               if not Is_Finite (V) then
                  return El.Overflow;
               end if;
            end;
         end loop;
      end;
      return Reactions (Item, Axial, Disp, React);
   end Solve;
   function Frame_Solve
     (Item : Frame; Work, Disp, React : in out Real_Array) return Error
   is
      E            : constant Error := Modl.Check (Item);
      Change, Norm : Real;
   begin
      if E.Kind /= Success then
         return E;
      end if;
      declare
         F : constant Error :=
           Modl.Check_Slices (Modl.Dofs (Item), Work, Disp, React);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      return Solve (Item, [], [], Work, Disp, React, Change, Norm);
   end Frame_Solve;
   function Member_End_Forces
     (Item : Frame; Disp : Real_Array; Output : out Force_Array) return Error
   is
      E : constant Error := Modl.Check (Item);
      P : Member_Parts;
   begin
      if E.Kind /= Success then
         return E;
      end if;
      if Disp'Length /= Modl.Dofs (Item) then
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
            Q := Forces (P, Disp);
            if Values (Q).Kind /= Success then
               return El.Overflow;
            end if;
            Output (Output'First + J) := Q;
         end;
      end loop;
      return (Success, 0, 0);
   end Member_End_Forces;
   function Axial_Check
     (Item : Frame; Axial, Work, Disp, React : Real_Array) return Error;
   function Axial_Check
     (Item : Frame; Axial, Work, Disp, React : Real_Array) return Error is
   begin
      if Axial'Length /= Item.Members'Length then
         return El.Invalid ("axial", "must hold one finite value per member");
      end if;
      for X of Axial loop
         if not Is_Finite (X) then
            return El.Invalid ("axial", "must be finite");
         end if;
      end loop;
      return Modl.Check_Slices (Modl.Dofs (Item), Work, Disp, React);
   end Axial_Check;
   function Frame_Solve_With_Axial
     (Item : Frame; Axial : Real_Array; Work, Disp, React : in out Real_Array)
      return Error
   is
      E            : constant Error := Modl.Check (Item);
      Change, Norm : Real;
   begin
      if E.Kind /= Success then
         return E;
      end if;
      declare
         F : constant Error := Axial_Check (Item, Axial, Work, Disp, React);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      return Solve (Item, Axial, [], Work, Disp, React, Change, Norm);
   end Frame_Solve_With_Axial;
   function Frame_Solve_P_Delta
     (Item                     : Frame;
      Max_Iter                 : Natural;
      Tol                      : Real;
      Axial, Work, Disp, React : in out Real_Array;
      Iterations               : out Natural) return Error
   is
      E            : constant Error := Modl.Check (Item);
      Change, Norm : Real;
      P            : Member_Parts;
   begin
      Iterations := 0;
      if E.Kind /= Success then
         return E;
      end if;
      if Max_Iter = 0 then
         return El.Invalid ("max_iter", "must be at least one");
      end if;
      declare
         F : constant Error := El.Positive_Value ("tol", Tol);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      declare
         F : constant Error := Axial_Check (Item, Axial, Work, Disp, React);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      Axial := [others => Zero];
      Disp := [others => Zero];
      for Iteration in 1 .. Max_Iter loop
         declare
            F : constant Error :=
              Solve (Item, Axial, [], Work, Disp, React, Change, Norm);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         for J in 0 .. Integer (Axial'Length) - 1 loop
            declare
               F : constant Error := Parts (Item, J, P);
            begin
               if F.Kind /= Success then
                  return F;
               end if;
            end;
            declare
               Q : constant Vector_6 := Forces (P, Disp);
            begin
               if Values (Q).Kind /= Success then
                  return El.Overflow;
               end if;
               Axial (Axial'First + J) := Q (3) * Half - Q (0) * Half;
               if not Is_Finite (Axial (Axial'First + J)) then
                  return El.Overflow;
               end if;
            end;
         end loop;
         if Change / Tol <= Norm then
            Iterations := Iteration;
            return (Success, 0, 0);
         end if;
      end loop;
      return (No_Value, 0, 33, "P-Delta iteration did not converge");
   end Frame_Solve_P_Delta;
   function Frame_Solve_Prescribed
     (Item              : Frame;
      Prescribed        : Real_Array;
      Work, Disp, React : in out Real_Array) return Error
   is
      E            : constant Error := Modl.Check (Item);
      Change, Norm : Real;
   begin
      if E.Kind /= Success then
         return E;
      end if;
      if Prescribed'Length /= Modl.Dofs (Item) then
         return El.Invalid ("prescribed", "must hold one value per dof");
      end if;
      for X of Prescribed loop
         if not Is_Finite (X) then
            return El.Invalid ("prescribed", "must be finite");
         end if;
      end loop;
      for D in 0 .. Integer (Prescribed'Length) - 1 loop
         if Get (Prescribed, D) /= Zero and then not Fixed (Item, D) then
            return El.Invalid ("prescribed", "requires fixed components");
         end if;
      end loop;
      declare
         F : constant Error :=
           Modl.Check_Slices (Modl.Dofs (Item), Work, Disp, React);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      if (for all X of Prescribed => X = Zero) then
         return Frame_Solve (Item, Work, Disp, React);
      end if;
      return Solve (Item, [], Prescribed, Work, Disp, React, Change, Norm);
   end Frame_Solve_Prescribed;
end Ricemath_Frame.Frames;
