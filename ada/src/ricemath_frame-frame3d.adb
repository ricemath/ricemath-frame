with Ricemath_Frame.Float_Helpers;
with Ricemath_Frame.Linalg;
with Ricemath_Frame.Model;

package body Ricemath_Frame.Frame3d
  with SPARK_Mode => Off
is
   use N;
   package Helpers is new Ricemath_Frame.Float_Helpers (Real);
   package Modl is new Ricemath_Frame.Model (Real, N);
   package Lin is new Ricemath_Frame.Linalg (Real, N);

   type Vector_4 is array (Natural range 0 .. 3) of Real;
   type Index_4 is array (Natural range 0 .. 3) of Natural;
   type Index_12 is array (Natural range 0 .. 11) of Natural;
   type Block_4 is array (Natural range 0 .. 3) of Vector_4;
   type Int_Array is array (Natural range <>) of Integer;
   type Axes_Value is record
      L : Real;
      R : Axes_3;
   end record;
   type Part is record
      R   : Axes_3;
      K   : Matrix_12;
      Fef : Vector_12;
   end record;
   package Axes_Pack is new Value_Results (Axes_Value);

   function C (Value : Long_Float) return Real
   is (Real (Value));

   function Invalid (Name, Reason : String) return Error
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);

   function Overflow return Error
   is (No_Value, 0, 42, "a result is not a finite value of the type");

   function Fail_Matrix (F : Error) return Matrix_Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       elsif F.Kind = Unstable
       then (Unstable, 0, 0, F)
       else (No_Value, 0, F.Reason_Length, F));

   function Fail_Axes (F : Error) return Axes_Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));

   function Fail_Real (F : Error) return Real_Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));

   function Fail_Pack (F : Error) return Axes_Pack.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));

   function First (A, B : Error) return Error
   is (if A.Kind /= Success then A else B);

   function Positive_Value (Name : String; X : Real) return Error
   is (if Helpers.Is_Finite (X) and then X > Zero
       then (Success, 0, 0)
       else Invalid (Name, "must be finite and greater than 0"));

   function Finite_3 (Name : String; V : Vector_3) return Error;
   function Finite_3 (Name : String; V : Vector_3) return Error is
   begin
      for X of V loop
         if not Helpers.Is_Finite (X) then
            return Invalid (Name, "must be finite");
         end if;
      end loop;
      return (Success, 0, 0);
   end Finite_3;

   function All_Finite (V : Vector_12) return Boolean;
   function All_Finite (V : Vector_12) return Boolean is
   begin
      for X of V loop
         if not Helpers.Is_Finite (X) then
            return False;
         end if;
      end loop;
      return True;
   end All_Finite;

   function Finite_6 (V : Vector_6) return Boolean;
   function Finite_6 (V : Vector_6) return Boolean is
   begin
      for X of V loop
         if not Helpers.Is_Finite (X) then
            return False;
         end if;
      end loop;
      return True;
   end Finite_6;

   function Get (A : Real_Array; I : Natural) return Real
   is (if I < A'Length then A (A'First + I) else Zero);

   procedure Add (A : in out Real_Array; I : Natural; V : Real);
   procedure Add (A : in out Real_Array; I : Natural; V : Real) is
   begin
      if I < A'Length then
         A (A'First + I) := A (A'First + I) + V;
      end if;
   end Add;

   function Dot3 (A, B : Vector_3) return Real
   is (A (0) * B (0) + A (1) * B (1) + A (2) * B (2));

   function Dot12 (A, B : Vector_12) return Real;
   function Dot12 (A, B : Vector_12) return Real is
      S : Real := Zero;
   begin
      for I in 0 .. 11 loop
         S := S + A (I) * B (I);
      end loop;
      return S;
   end Dot12;

   function Norm3 (V : Vector_3) return Real
   is (Helpers.Hypot (Helpers.Hypot (V (0), V (1)), V (2)));

   function Cross (A, B : Vector_3) return Vector_3
   is ([A (1) * B (2) - A (2) * B (1),
        A (2) * B (0) - A (0) * B (2),
        A (0) * B (1) - A (1) * B (0)]);

   function Zero_Part return Part
   is (R   => [others => [others => Zero]],
       K   => [others => [others => Zero]],
       Fef => [others => Zero]);

   function Member_Axes (Start, Finish, Up : Vector_3) return Axes_Pack.Result;
   function Member_Axes (Start, Finish, Up : Vector_3) return Axes_Pack.Result
   is
      D, X, Y, P             : Vector_3;
      L, Size, Along, Height : Real;
   begin
      declare
         F : constant Error :=
           First
             (Finite_3 ("start", Start),
              First (Finite_3 ("end", Finish), Finite_3 ("up", Up)));
      begin
         if F.Kind /= Success then
            return Fail_Pack (F);
         end if;
      end;
      D :=
        [Finish (0) - Start (0),
         Finish (1) - Start (1),
         Finish (2) - Start (2)];
      L := Norm3 (D);
      if not (Helpers.Is_Finite (L) and then L > Zero) then
         return Fail_Pack (Invalid ("end", "gives a member of length zero"));
      end if;
      X := [D (0) / L, D (1) / L, D (2) / L];
      Size := Norm3 (Up);
      Along := Dot3 (Up, X);
      P :=
        [Up (0) - Along * X (0),
         Up (1) - Along * X (1),
         Up (2) - Along * X (2)];
      Height := Norm3 (P);
      if not (Helpers.Is_Finite (Size)
              and then Height > C (64.0) * Epsilon * Size)
      then
         return
           Fail_Pack (Invalid ("up", "must not be zero or along the member"));
      end if;
      Y := [P (0) / Height, P (1) / Height, P (2) / Height];
      return (Success, 0, 0, (L, [X, Y, Cross (X, Y)]));
   end Member_Axes;

   function Rotation (Start, Finish, Up : Vector_3) return Axes_Results.Result
   is
      A : constant Axes_Pack.Result := Member_Axes (Start, Finish, Up);
   begin
      if A.Kind /= Success then
         return Fail_Axes (A.Fault);
      end if;
      return (Success, 0, 0, A.Value.R);
   end Rotation;

   procedure Add_Bending
     (K : in out Matrix_12; Slots : Index_4; Block : Block_4; Sign : Real);
   procedure Add_Bending
     (K : in out Matrix_12; Slots : Index_4; Block : Block_4; Sign : Real)
   is
      Flip : constant Vector_4 := [One, Sign, One, Sign];
   begin
      for I in 0 .. 3 loop
         for J in 0 .. 3 loop
            K (Slots (I)) (Slots (J)) :=
              K (Slots (I)) (Slots (J)) + Flip (I) * Flip (J) * Block (I) (J);
         end loop;
      end loop;
   end Add_Bending;

   procedure Add_Bar (K : in out Matrix_12; A, B : Natural; S : Real);
   procedure Add_Bar (K : in out Matrix_12; A, B : Natural; S : Real) is
   begin
      K (A) (A) := S;
      K (B) (B) := S;
      K (A) (B) := -S;
      K (B) (A) := -S;
   end Add_Bar;

   function Bend_Block (A, B, Cc, D : Real) return Block_4
   is ([[A, B, -A, B], [B, Cc, -B, D], [-A, -B, A, -B], [B, D, -B, Cc]]);

   procedure Add_Plane
     (K : in out Matrix_12; Slots : Index_4; Ei, L, Sign : Real);
   procedure Add_Plane
     (K : in out Matrix_12; Slots : Index_4; Ei, L, Sign : Real)
   is
      A  : constant Real := C (12.0) * Ei / L / L / L;
      B  : constant Real := C (6.0) * Ei / L / L;
      Cc : constant Real := C (4.0) * Ei / L;
      D  : constant Real := C (2.0) * Ei / L;
   begin
      Add_Bending (K, Slots, Bend_Block (A, B, Cc, D), Sign);
   end Add_Plane;

   function Elastic (E, G, Area, Iy, Iz, J, L : Real) return Matrix_12;
   function Elastic (E, G, Area, Iy, Iz, J, L : Real) return Matrix_12 is
      K : Matrix_12 := [others => [others => Zero]];
   begin
      Add_Bar (K, 0, 6, E * Area / L);
      Add_Bar (K, 3, 9, G * J / L);
      Add_Plane (K, [1, 5, 7, 11], E * Iz, L, One);
      Add_Plane (K, [2, 4, 8, 10], E * Iy, L, -One);
      return K;
   end Elastic;

   procedure Add_Geometric (K : in out Matrix_12; Axial, L : Real);
   procedure Add_Geometric (K : in out Matrix_12; Axial, L : Real) is
      F  : constant Real := Axial / (C (30.0) * L);
      A  : constant Real := C (36.0) * F;
      B  : constant Real := C (3.0) * L * F;
      Cc : constant Real := C (4.0) * L * L * F;
      D  : constant Real := (-L) * L * F;
   begin
      Add_Bending (K, [1, 5, 7, 11], Bend_Block (A, B, Cc, D), One);
      Add_Bending (K, [2, 4, 8, 10], Bend_Block (A, B, Cc, D), -One);
   end Add_Geometric;

   function Check_Section (E, G, Area, Iy, Iz, J : Real) return Error;
   function Check_Section (E, G, Area, Iy, Iz, J : Real) return Error is
   begin
      return
        First
          (Positive_Value ("e", E),
           First
             (Positive_Value ("g", G),
              First
                (Positive_Value ("area", Area),
                 First
                   (Positive_Value ("iy", Iy),
                    First
                      (Positive_Value ("iz", Iz), Positive_Value ("j", J))))));
   end Check_Section;

   function Checked (K : Matrix_12) return Matrix_Results.Result;
   function Checked (K : Matrix_12) return Matrix_Results.Result is
   begin
      for Row of K loop
         if not All_Finite (Row) then
            return Fail_Matrix (Overflow);
         end if;
      end loop;
      return (Success, 0, 0, K);
   end Checked;

   function Local_Stiffness
     (E, G, Area, Iy, Iz, J, L : Real) return Matrix_Results.Result
   is
      F : constant Error :=
        First (Check_Section (E, G, Area, Iy, Iz, J), Positive_Value ("l", L));
   begin
      if F.Kind /= Success then
         return Fail_Matrix (F);
      end if;
      return Checked (Elastic (E, G, Area, Iy, Iz, J, L));
   end Local_Stiffness;

   function To_Local (R : Axes_3; V : Vector_12) return Vector_12;
   function To_Local (R : Axes_3; V : Vector_12) return Vector_12 is
      Out_V : Vector_12 := [others => Zero];
      Part  : Vector_3;
   begin
      for Chunk in 0 .. 3 loop
         Part := [V (3 * Chunk), V (3 * Chunk + 1), V (3 * Chunk + 2)];
         for I in 0 .. 2 loop
            Out_V (3 * Chunk + I) := Dot3 (R (I), Part);
         end loop;
      end loop;
      return Out_V;
   end To_Local;

   function Transpose_Axes (R : Axes_3) return Axes_3;
   function Transpose_Axes (R : Axes_3) return Axes_3 is
      T : Axes_3;
   begin
      for I in 0 .. 2 loop
         for J in 0 .. 2 loop
            T (I) (J) := R (J) (I);
         end loop;
      end loop;
      return T;
   end Transpose_Axes;

   function To_Global (R : Axes_3; V : Vector_12) return Vector_12
   is (To_Local (Transpose_Axes (R), V));

   function Transpose_Matrix (K : Matrix_12) return Matrix_12;
   function Transpose_Matrix (K : Matrix_12) return Matrix_12 is
      T : Matrix_12;
   begin
      for I in 0 .. 11 loop
         for J in 0 .. 11 loop
            T (I) (J) := K (J) (I);
         end loop;
      end loop;
      return T;
   end Transpose_Matrix;

   function Rotate_Matrix (R : Axes_3; K : Matrix_12) return Matrix_12;
   function Rotate_Matrix (R : Axes_3; K : Matrix_12) return Matrix_12 is
      Half : Matrix_12;
      Mid  : Matrix_12;
   begin
      for I in 0 .. 11 loop
         Half (I) := To_Global (R, K (I));
      end loop;
      Mid := Transpose_Matrix (Half);
      for I in 0 .. 11 loop
         Mid (I) := To_Global (R, Mid (I));
      end loop;
      return Transpose_Matrix (Mid);
   end Rotate_Matrix;

   function Global_Stiffness
     (E, G, Area, Iy, Iz, J : Real; Start, Finish, Up : Vector_3)
      return Matrix_Results.Result
   is
      A : constant Axes_Pack.Result := Member_Axes (Start, Finish, Up);
   begin
      if A.Kind /= Success then
         return Fail_Matrix (A.Fault);
      end if;
      declare
         K : constant Matrix_Results.Result :=
           Local_Stiffness (E, G, Area, Iy, Iz, J, A.Value.L);
      begin
         if K.Kind /= Success then
            return K;
         end if;
         return Checked (Rotate_Matrix (A.Value.R, K.Value));
      end;
   end Global_Stiffness;

   function Node (Item : Frame3; I : Natural) return Vector_3
   is (if I < Item.Nodes'Length
       then Item.Nodes (Item.Nodes'First + I)
       else [others => Zero]);

   function Check_Nodes (Item : Frame3) return Error;
   function Check_Nodes (Item : Frame3) return Error is
   begin
      for P of Item.Nodes.all loop
         if Finite_3 ("nodes", P).Kind /= Success then
            return Invalid ("nodes", "must be finite");
         end if;
      end loop;
      return (Success, 0, 0);
   end Check_Nodes;

   function Check_Members (Item : Frame3) return Error;
   function Check_Members (Item : Frame3) return Error is
      N : constant Natural := Item.Nodes'Length;
   begin
      for M of Item.Members.all loop
         if M.Start >= N or else M.Finish >= N then
            return Invalid ("members", "node index out of range");
         end if;
         declare
            F : constant Error :=
              Check_Section (M.E, M.G, M.Area, M.Iy, M.Iz, M.J);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         declare
            A : constant Axes_Pack.Result :=
              Member_Axes (Node (Item, M.Start), Node (Item, M.Finish), M.Up);
         begin
            if A.Kind /= Success then
               return A.Fault;
            end if;
         end;
      end loop;
      return (Success, 0, 0);
   end Check_Members;

   function Spring_Ok (V : Vector_6) return Boolean;
   function Spring_Ok (V : Vector_6) return Boolean is
   begin
      for X of V loop
         if not (Helpers.Is_Finite (X) and then X >= Zero) then
            return False;
         end if;
      end loop;
      return True;
   end Spring_Ok;

   function Check_Supports (Item : Frame3) return Error;
   function Check_Supports (Item : Frame3) return Error is
      N : constant Natural := Item.Nodes'Length;
   begin
      for S of Item.Supports.all loop
         if S.Node >= N or else not Spring_Ok (S.Spring) then
            return Invalid ("supports", "bad node index or spring");
         end if;
      end loop;
      return (Success, 0, 0);
   end Check_Supports;

   function Check_Loads (Item : Frame3) return Error;
   function Check_Loads (Item : Frame3) return Error is
      N : constant Natural := Item.Nodes'Length;
   begin
      for P of Item.Loads.all loop
         if P.Node >= N then
            return Invalid ("loads", "node index out of range");
         elsif not Finite_6 (P.Load) then
            return Invalid ("loads", "must be finite");
         end if;
      end loop;
      return (Success, 0, 0);
   end Check_Loads;

   function Check_Member_Loads (Item : Frame3) return Error;
   function Check_Member_Loads (Item : Frame3) return Error is
   begin
      for Q of Item.Member_Loads.all loop
         if Q.Member_Index >= Item.Members'Length then
            return Invalid ("member_loads", "member index out of range");
         elsif not All_Finite (Q.Fef) then
            return Invalid ("member_loads", "must be finite");
         end if;
      end loop;
      return (Success, 0, 0);
   end Check_Member_Loads;

   function Check (Item : Frame3) return Error;
   function Check (Item : Frame3) return Error is
   begin
      return
        First
          (Check_Nodes (Item),
           First
             (Check_Members (Item),
              First
                (Check_Supports (Item),
                 First (Check_Loads (Item), Check_Member_Loads (Item)))));
   end Check;

   function Restraint (Item : Frame3; D : Natural) return Vector_3;
   function Restraint (Item : Frame3; D : Natural) return Vector_3 is
      Fixed  : Boolean := False;
      Spring : Real := Zero;
      Node   : constant Natural := D / 6;
      Comp   : constant Natural := D mod 6;
   begin
      for S of Item.Supports.all loop
         if S.Node = Node then
            Fixed := Fixed or S.Fixed (Comp);
            Spring := Spring + S.Spring (Comp);
         end if;
      end loop;
      return [(if Fixed then One else Zero), Spring, Zero];
   end Restraint;

   function Held (Item : Frame3; D : Natural) return Boolean
   is (Restraint (Item, D) (0) = One);

   function Spring_Of (Item : Frame3; D : Natural) return Real
   is (Restraint (Item, D) (1));

   function Dofs (M : Member3) return Index_12;
   function Dofs (M : Member3) return Index_12 is
      R    : Index_12;
      Node : Natural;
   begin
      for I in 0 .. 11 loop
         Node := (if I < 6 then M.Start else M.Finish);
         R (I) := 6 * Node + I mod 6;
      end loop;
      return R;
   end Dofs;

   procedure Eliminate
     (K : in out Matrix_12; Fef : in out Vector_12; C : Natural; Pivot : Real);
   procedure Eliminate
     (K : in out Matrix_12; Fef : in out Vector_12; C : Natural; Pivot : Real)
   is
      Row   : constant Vector_12 := K (C);
      Force : constant Real := Fef (C);
      Ratio : Real;
   begin
      for I in 0 .. 11 loop
         Ratio := Row (I) / Pivot;
         Fef (I) := Fef (I) - Ratio * Force;
         for J in 0 .. 11 loop
            K (I) (J) := K (I) (J) - Ratio * Row (J);
         end loop;
      end loop;
      for I in 0 .. 11 loop
         if I = C then
            K (I) := [others => Zero];
         else
            K (I) (C) := Zero;
         end if;
      end loop;
      Fef (C) := Zero;
   end Eliminate;

   function Condense
     (K        : in out Matrix_12;
      Original : Matrix_12;
      Fef      : in out Vector_12;
      M        : Member3) return Error;
   function Condense
     (K        : in out Matrix_12;
      Original : Matrix_12;
      Fef      : in out Vector_12;
      M        : Member3) return Error
   is
      Limit : constant Real := Pivot_Ulps * Epsilon;
   begin
      for C in 0 .. 11 loop
         if M.Release (C) and then not (K (C) (C) > Limit * Original (C) (C))
         then
            return (Unstable, 0, 0, Dofs (M) (C));
         elsif M.Release (C) then
            Eliminate (K, Fef, C, K (C) (C));
         end if;
      end loop;
      return (Success, 0, 0);
   end Condense;

   function Sum_Fef (Item : Frame3; Index : Natural) return Vector_12;
   function Sum_Fef (Item : Frame3; Index : Natural) return Vector_12 is
      Fef : Vector_12 := [others => Zero];
   begin
      for Q of Item.Member_Loads.all loop
         if Q.Member_Index = Index then
            for I in 0 .. 11 loop
               Fef (I) := Fef (I) + Q.Fef (I);
            end loop;
         end if;
      end loop;
      return Fef;
   end Sum_Fef;

   function Parts
     (Item : Frame3; Index : Natural; Axial : Real; P : out Part) return Error;
   function Parts
     (Item : Frame3; Index : Natural; Axial : Real; P : out Part) return Error
   is
      M        : Member3 renames Item.Members (Item.Members'First + Index);
      A        : constant Axes_Pack.Result :=
        Member_Axes (Node (Item, M.Start), Node (Item, M.Finish), M.Up);
      Original : Matrix_12;
   begin
      P := Zero_Part;
      if A.Kind /= Success then
         return A.Fault;
      end if;
      P.R := A.Value.R;
      P.K := Elastic (M.E, M.G, M.Area, M.Iy, M.Iz, M.J, A.Value.L);
      Original := P.K;
      Add_Geometric (P.K, Axial, A.Value.L);
      P.Fef := Sum_Fef (Item, Index);
      return Condense (P.K, Original, P.Fef, M);
   end Parts;

   function Taken (Ds : Index_12; U : Real_Array) return Vector_12;
   function Taken (Ds : Index_12; U : Real_Array) return Vector_12 is
      V : Vector_12;
   begin
      for I in 0 .. 11 loop
         V (I) := Get (U, Ds (I));
      end loop;
      return V;
   end Taken;

   function Forces
     (P : Part; Ds : Index_12; U : Real_Array; Q : out Vector_12) return Error;
   function Forces
     (P : Part; Ds : Index_12; U : Real_Array; Q : out Vector_12) return Error
   is
      Ul : constant Vector_12 := To_Local (P.R, Taken (Ds, U));
   begin
      Q := P.Fef;
      for I in 0 .. 11 loop
         Q (I) := Q (I) + Dot12 (P.K (I), Ul);
      end loop;
      if not All_Finite (Q) then
         return Overflow;
      end if;
      return (Success, 0, 0);
   end Forces;

   procedure Build_Free
     (Item : Frame3; N : Natural; Free_Of : out Int_Array; Nf : out Natural);
   procedure Build_Free
     (Item : Frame3; N : Natural; Free_Of : out Int_Array; Nf : out Natural) is
   begin
      Nf := 0;
      for D in 0 .. N - 1 loop
         if Held (Item, D) then
            Free_Of (D) := -1;
         else
            Free_Of (D) := Integer (Nf);
            Nf := Nf + 1;
         end if;
      end loop;
   end Build_Free;

   function Assemble
     (Item     : Frame3;
      Axial    : Real_Array;
      Free_Of  : Int_Array;
      Nf       : Natural;
      Mat, Rhs : in out Real_Array) return Error;
   function Assemble
     (Item     : Frame3;
      Axial    : Real_Array;
      Free_Of  : Int_Array;
      Nf       : Natural;
      Mat, Rhs : in out Real_Array) return Error
   is
      P    : Part;
      Kg   : Matrix_12;
      Fg   : Vector_12;
      Ds   : Index_12;
      A, B : Integer;
   begin
      for I in 0 .. Item.Members'Length - 1 loop
         declare
            F : constant Error := Parts (Item, I, Get (Axial, I), P);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         Kg := Rotate_Matrix (P.R, P.K);
         Fg := To_Global (P.R, P.Fef);
         Ds := Dofs (Item.Members (Item.Members'First + I));
         for Row in 0 .. 11 loop
            A := Free_Of (Ds (Row));
            if A >= 0 then
               Add (Rhs, Natural (A), -Fg (Row));
               for Col in 0 .. 11 loop
                  B := Free_Of (Ds (Col));
                  if B >= 0 then
                     Add (Mat, Natural (A) * Nf + Natural (B), Kg (Row) (Col));
                  end if;
               end loop;
            end if;
         end loop;
      end loop;
      for Load of Item.Loads.all loop
         for J in 0 .. 5 loop
            A := Free_Of (6 * Load.Node + J);
            if A >= 0 then
               Add (Rhs, Natural (A), Load.Load (J));
            end if;
         end loop;
      end loop;
      for D in 0 .. Free_Of'Length - 1 loop
         A := Free_Of (D);
         if A >= 0 then
            Add (Mat, Natural (A) * Nf + Natural (A), Spring_Of (Item, D));
         end if;
      end loop;
      return (Success, 0, 0);
   end Assemble;

   function Global_Free
     (Free_Of : Int_Array; Reduced : Natural) return Natural;
   function Global_Free (Free_Of : Int_Array; Reduced : Natural) return Natural
   is
   begin
      for D in 0 .. Free_Of'Length - 1 loop
         if Free_Of (D) = Integer (Reduced) then
            return D;
         end if;
      end loop;
      return Free_Of'Length;
   end Global_Free;

   function Write_Disp
     (U            : in out Real_Array;
      Rhs          : Real_Array;
      Free_Of      : Int_Array;
      Change, Size : out Real) return Error;
   function Write_Disp
     (U            : in out Real_Array;
      Rhs          : Real_Array;
      Free_Of      : Int_Array;
      Change, Size : out Real) return Error
   is
      Next : Real;
      Slot : Integer;
   begin
      Change := Zero;
      Size := Zero;
      for D in 0 .. U'Length - 1 loop
         Slot := Free_Of (D);
         Next := (if Slot < 0 then Zero else Rhs (Rhs'First + Natural (Slot)));
         if not Helpers.Is_Finite (Next) then
            return Overflow;
         end if;
         if abs (Next - U (U'First + D)) > Change then
            Change := abs (Next - U (U'First + D));
         end if;
         if abs Next > Size then
            Size := abs Next;
         end if;
         U (U'First + D) := Next;
      end loop;
      return (Success, 0, 0);
   end Write_Disp;

   function Recover
     (Item : Frame3; Axial, Disp : Real_Array; React : in out Real_Array)
      return Error;
   function Recover
     (Item : Frame3; Axial, Disp : Real_Array; React : in out Real_Array)
      return Error
   is
      N  : constant Natural := Disp'Length;
      P  : Part;
      Q  : Vector_12;
      G  : Vector_12;
      Ds : Index_12;
      H  : Real;
   begin
      for I in React'Range loop
         React (I) := Zero;
      end loop;
      for I in 0 .. Item.Members'Length - 1 loop
         declare
            F : constant Error := Parts (Item, I, Get (Axial, I), P);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         Ds := Dofs (Item.Members (Item.Members'First + I));
         declare
            F : constant Error := Forces (P, Ds, Disp, Q);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         G := To_Global (P.R, Q);
         for J in 0 .. 11 loop
            Add (React, Ds (J), G (J));
         end loop;
      end loop;
      for Load of Item.Loads.all loop
         for J in 0 .. 5 loop
            Add (React, 6 * Load.Node + J, -Load.Load (J));
         end loop;
      end loop;
      for D in 0 .. N - 1 loop
         if not Held (Item, D) then
            H := Spring_Of (Item, D);
            React (React'First + D) := -(H * Get (Disp, D));
         end if;
         if not Helpers.Is_Finite (React (React'First + D)) then
            return Overflow;
         end if;
      end loop;
      return (Success, 0, 0);
   end Recover;

   procedure Clear (A : in out Real_Array);
   procedure Clear (A : in out Real_Array) is
   begin
      for I in A'Range loop
         A (I) := Zero;
      end loop;
   end Clear;

   function Step
     (Item         : Frame3;
      Axial        : Real_Array;
      W, U, Rct    : in out Real_Array;
      Change, Size : out Real) return Error;
   function Step
     (Item         : Frame3;
      Axial        : Real_Array;
      W, U, Rct    : in out Real_Array;
      Change, Size : out Real) return Error
   is
      N  : constant Natural := U'Length;
      Nf : Natural;
   begin
      Change := Zero;
      Size := Zero;
      declare
         Free_Of : Int_Array (0 .. N - 1);
      begin
         Build_Free (Item, N, Free_Of, Nf);
         declare
            Mat : Real_Array renames W (W'First .. W'First + Nf * Nf - 1);
            Rhs : Real_Array renames
              W (W'First + Nf * Nf .. W'First + Nf * Nf + Nf - 1);
         begin
            Clear (Mat);
            Clear (Rhs);
            declare
               F : constant Error :=
                 Assemble (Item, Axial, Free_Of, Nf, Mat, Rhs);
            begin
               if F.Kind /= Success then
                  return F;
               end if;
            end;
            declare
               F : constant Error := Lin.Ldlt_Solve (Mat, Rhs);
            begin
               if F.Kind = Unstable then
                  return (Unstable, 0, 0, Global_Free (Free_Of, F.Dof));
               elsif F.Kind /= Success then
                  return F;
               end if;
            end;
            declare
               F : constant Error :=
                 Write_Disp (U, Rhs, Free_Of, Change, Size);
            begin
               if F.Kind /= Success then
                  return F;
               end if;
            end;
         end;
      end;
      return Recover (Item, Axial, U, Rct);
   end Step;

   function Solve (Item : Frame3; W, U, Rct : in out Real_Array) return Error
   is
      F            : constant Error := Check (Item);
      N            : Natural;
      Change, Size : Real;
      Empty        : Real_Array (1 .. 0);
   begin
      if F.Kind /= Success then
         return F;
      end if;
      N := 6 * Item.Nodes'Length;
      declare
         F : constant Error := Modl.Check_Slices (N, W, U, Rct);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      return Step (Item, Empty, W, U, Rct, Change, Size);
   end Solve;

   function Update_Axial
     (Item : Frame3; Axial : in out Real_Array; Disp : Real_Array)
      return Error;
   function Update_Axial
     (Item : Frame3; Axial : in out Real_Array; Disp : Real_Array) return Error
   is
      P : Part;
      Q : Vector_12;
      M : Member3;
   begin
      for I in 0 .. Item.Members'Length - 1 loop
         declare
            F : constant Error := Parts (Item, I, Get (Axial, I), P);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         M := Item.Members (Item.Members'First + I);
         declare
            F : constant Error := Forces (P, Dofs (M), Disp, Q);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         Axial (Axial'First + I) := Q (6) * Half - Q (0) * Half;
      end loop;
      return (Success, 0, 0);
   end Update_Axial;

   function Solve_P_Delta_Gs
     (Item      : Frame3;
      Max_Iter  : Natural;
      Tol       : Real;
      Axial     : in out Real_Array;
      W, U, Rct : in out Real_Array;
      Count     : out Natural) return Error
   is
      Change, Size : Real;
      Reason       : constant String := "P-Delta iteration did not converge";
   begin
      Count := 0;
      declare
         F : constant Error := Check (Item);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      if Max_Iter = 0 then
         return Invalid ("max_iter", "must be at least one");
      end if;
      declare
         F : constant Error := Positive_Value ("tol", Tol);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      if Axial'Length /= Item.Members'Length then
         return Invalid ("axial", "must hold one value per member");
      end if;
      declare
         F : constant Error :=
           Modl.Check_Slices (6 * Item.Nodes'Length, W, U, Rct);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      Clear (Axial);
      Clear (U);
      for Iteration in 1 .. Max_Iter loop
         declare
            F : constant Error := Step (Item, Axial, W, U, Rct, Change, Size);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         declare
            F : constant Error := Update_Axial (Item, Axial, U);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         if Change / Tol <= Size then
            Count := Iteration;
            return (Success, 0, 0);
         end if;
      end loop;
      return (No_Value, 0, Reason'Length, Reason);
   end Solve_P_Delta_Gs;

   function Amplify_P_Delta_Af
     (First_Order, P, P_Cr : Real) return Real_Results.Result
   is
      V : Real;
   begin
      if not Helpers.Is_Finite (First_Order) then
         return Fail_Real (Invalid ("first_order", "must be finite"));
      end if;
      declare
         F : constant Error := Positive_Value ("p_cr", P_Cr);
      begin
         if F.Kind /= Success then
            return Fail_Real (F);
         end if;
      end;
      if not (P >= Zero and then P < P_Cr) then
         return
           Fail_Real (Invalid ("p", "must be at least 0 and less than p_cr"));
      end if;
      V := First_Order / (One - P / P_Cr);
      if not Helpers.Is_Finite (V) then
         return Fail_Real (Overflow);
      end if;
      return (Success, 0, 0, V);
   end Amplify_P_Delta_Af;

   function Member_End_Forces
     (Item : Frame3; U : Real_Array; Output : out Force_Array) return Error
   is
      P : Part;
      Q : Vector_12;
   begin
      declare
         F : constant Error := Check (Item);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      if U'Length /= 6 * Item.Nodes'Length then
         return Invalid ("disp", "must hold one value per degree of freedom");
      elsif not (for all X of U => Helpers.Is_Finite (X)) then
         return Invalid ("disp", "must be finite");
      elsif Output'Length /= Item.Members'Length then
         return Invalid ("out", "must hold one vector per member");
      end if;
      for I in 0 .. Output'Length - 1 loop
         declare
            F : constant Error := Parts (Item, I, Zero, P);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         declare
            F : constant Error :=
              Forces (P, Dofs (Item.Members (Item.Members'First + I)), U, Q);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
         Output (Output'First + I) := Q;
      end loop;
      return (Success, 0, 0);
   end Member_End_Forces;

   function Cases_Match (Cases : Case_List; Count : Natural) return Boolean;
   function Cases_Match (Cases : Case_List; Count : Natural) return Boolean is
   begin
      for C of Cases loop
         if C.all'Length /= Count then
            return False;
         end if;
      end loop;
      return True;
   end Cases_Match;

   function Cases_Finite (Cases : Case_List) return Boolean;
   function Cases_Finite (Cases : Case_List) return Boolean is
   begin
      for C of Cases loop
         for X of C.all loop
            if not Helpers.Is_Finite (X) then
               return False;
            end if;
         end loop;
      end loop;
      return True;
   end Cases_Finite;

   function Combine
     (Cases : Case_List; Factors : Real_Array; Output : out Real_Array)
      return Error
   is
      Sum : Real;
   begin
      if not Cases_Match (Cases, Output'Length) then
         return Invalid ("cases", "each case must be as long as out");
      elsif not Cases_Finite (Cases) then
         return Invalid ("cases", "must be finite");
      elsif Factors'Length /= Cases'Length then
         return Invalid ("factors", "must hold one value per case");
      elsif not (for all X of Factors => Helpers.Is_Finite (X)) then
         return Invalid ("factors", "must be finite");
      end if;
      for I in 0 .. Output'Length - 1 loop
         Sum := Zero;
         for K in 0 .. Cases'Length - 1 loop
            Sum :=
              Sum
              + Factors (Factors'First + K)
                * Get (Cases (Cases'First + K).all, I);
         end loop;
         if not Helpers.Is_Finite (Sum) then
            return Overflow;
         end if;
         Output (Output'First + I) := Sum;
      end loop;
      return (Success, 0, 0);
   end Combine;
end Ricemath_Frame.Frame3d;
