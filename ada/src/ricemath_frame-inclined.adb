with Ricemath_Frame.Float_Helpers;

package body Ricemath_Frame.Inclined is
   package H is new Ricemath_Frame.Float_Helpers (Real);

   function Invalid (Name, Reason : String) return Error
   is ((Invalid_Input, Name'Length, Reason'Length, Name, Reason));

   Bad_Node : constant String := "must be a node of the system";

   function Check_Axes (Cos, Sin : Real) return Error;
   function Check_Axes (Cos, Sin : Real) return Error is
      Norm : constant Real := Cos * Cos + Sin * Sin;
      Tol  : constant Real := H.From_F64 (64.0) * N.Epsilon;
   begin
      if not (H.Is_Finite (Cos)
              and then H.Is_Finite (Sin)
              and then H.Abs_Of (Norm - N.One) <= Tol)
      then
         return Invalid ("cos", "cos^2 + sin^2 must be 1 within 64 eps");
      end if;
      return (Success, 0, 0);
   end Check_Axes;

   --  Apply T (or T^T when Back) to the translation pair at At_Index.
   procedure Rot_2
     (V        : in out N.Real_Array;
      At_Index : Natural;
      Cos, Sin : Real;
      Back     : Boolean);
   procedure Rot_2
     (V        : in out N.Real_Array;
      At_Index : Natural;
      Cos, Sin : Real;
      Back     : Boolean)
   is
      X : constant Real := V (At_Index);
      Y : constant Real := V (At_Index + 1);
      S : constant Real := (if Back then N.Zero - Sin else Sin);
   begin
      V (At_Index) := Cos * X + S * Y;
      V (At_Index + 1) := Cos * Y - S * X;
   end Rot_2;

   function Inclined_Rotation (Cos, Sin : Real; T : out Matrix_3) return Error
   is
      Fault : constant Error := Check_Axes (Cos, Sin);
      Z     : constant Real := N.Zero;
   begin
      T := [others => [others => Z]];
      if Fault.Kind = Success then
         T := [[Cos, Sin, Z], [Z - Sin, Cos, Z], [Z, Z, N.One]];
      end if;
      return Fault;
   end Inclined_Rotation;

   function Inclined_Restrain
     (K, F : in out N.Real_Array; Node : Natural; Cos, Sin : Real) return Error
   is
      Fault : constant Error := Check_Axes (Cos, Sin);
      Count : constant Natural := F'Length;
   begin
      if Fault.Kind /= Success then
         return Fault;
      end if;
      if Count > 0 and then Count > K'Length / Count then
         return Invalid ("k", "must hold at least n * n values");
      end if;
      if Node >= Count / 3 then
         return Invalid ("node", Bad_Node);
      end if;
      for I in F'Range loop
         if not H.Is_Finite (F (I)) then
            return Invalid ("k", "must be finite");
         end if;
      end loop;
      for I in 0 .. Count * Count - 1 loop
         if not H.Is_Finite (K (K'First + I)) then
            return Invalid ("k", "must be finite");
         end if;
      end loop;
      declare
         P : constant Natural := 3 * Node;
         O : constant Natural := K'First;
      begin
         for J in 0 .. Count - 1 loop
            declare
               X : constant Real := K (O + P * Count + J);
               Y : constant Real := K (O + (P + 1) * Count + J);
            begin
               K (O + P * Count + J) := Cos * X + Sin * Y;
               K (O + (P + 1) * Count + J) := Cos * Y - Sin * X;
            end;
         end loop;
         for I in 0 .. Count - 1 loop
            Rot_2 (K, O + I * Count + P, Cos, Sin, False);
         end loop;
         Rot_2 (F, F'First + P, Cos, Sin, False);
         for I in 0 .. Count - 1 loop
            K (O + I * Count + P + 1) := N.Zero;
            K (O + (P + 1) * Count + I) := N.Zero;
         end loop;
         K (O + (P + 1) * (Count + 1)) := N.One;
         F (F'First + P + 1) := N.Zero;
      end;
      return (Success, 0, 0);
   end Inclined_Restrain;

   function Inclined_Restore
     (V : in out N.Real_Array; Node : Natural; Cos, Sin : Real) return Error
   is
      Fault : constant Error := Check_Axes (Cos, Sin);
   begin
      if Fault.Kind /= Success then
         return Fault;
      end if;
      if Node >= V'Length / 3 then
         return Invalid ("node", Bad_Node);
      end if;
      for I in V'Range loop
         if not H.Is_Finite (V (I)) then
            return Invalid ("v", "must be finite");
         end if;
      end loop;
      Rot_2 (V, V'First + 3 * Node, Cos, Sin, True);
      return (Success, 0, 0);
   end Inclined_Restore;
end Ricemath_Frame.Inclined;
