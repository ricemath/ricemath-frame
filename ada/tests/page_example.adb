with Ada.Text_IO; use Ada.Text_IO;
with Ada.Long_Float_Text_IO;
with Ricemath_Frame; use Ricemath_Frame;
with Ricemath_Frame.Element;
with Ricemath_Frame.Frames;
with Ricemath_Frame.Model;
with Ricemath_Frame.Diagram;
with Ricemath_Frame.Projection;
with Ricemath_Frame.Releases;
with Ricemath_Frame.Fixed_End;
procedure Page_Example is
   package N renames Float64;
   package El is new Ricemath_Frame.Element (Long_Float, N);
   package Fr is new Ricemath_Frame.Frames (Long_Float, N);
   package Md is new Ricemath_Frame.Model (Long_Float, N);
   package Dg is new Ricemath_Frame.Diagram (Long_Float, N);
   package Pj is new Ricemath_Frame.Projection (Long_Float, N);
   package Fe is new Ricemath_Frame.Fixed_End (Long_Float, N);
   package Rl is new Ricemath_Frame.Releases (Long_Float, N);
   procedure Show (X : Long_Float) is
   begin
      Ada.Long_Float_Text_IO.Put (X, Fore => 1, Aft => 3, Exp => 0);
      New_Line;
   end Show;
   Nodes : aliased constant N.Node_Array := [[0.0, 0.0], [4.0, 0.0]];
   Members : aliased constant N.Member_Array :=
     [(Start => 0, Finish => 1, E => 2.0E8, Area => 1.0E-2,
       Inertia => 8.0E-5, End_Releases => N.Neither)];
   Supports : aliased constant N.Support_Array :=
     [(Node => 0, Fix => [True, True, True], Spring => [0.0, 0.0, 0.0])];
   Loads : aliased constant N.Nodal_Load_Array :=
     [(Node => 1, Force => [0.0, -10.0, 0.0])];
   Mloads : aliased constant N.Member_Load_Array := [1 .. 0 => <>];
   Model : constant N.Frame :=
     (Nodes => Nodes'Unchecked_Access, Members => Members'Unchecked_Access,
      Supports => Supports'Unchecked_Access, Loads => Loads'Unchecked_Access,
      Member_Loads => Mloads'Unchecked_Access);
   Count : constant Natural := Md.Dofs (Model);
   W : N.Real_Array (1 .. Md.Work_Len (Count)) := [others => 0.0];
   U, Rct : N.Real_Array (1 .. Count) := [others => 0.0];
   Q : array (0 .. 0) of N.Vector_6;
begin
   Put_Line ("-- group 1: stiffness");
   declare
      K : constant El.Matrix_6_Results.Result :=
        El.Frame_Global_Stiffness (2.0E8, 1.0E-2, 8.0E-5, [0.0, 0.0], [4.0, 0.0]);
      T : constant El.Matrix_4_Results.Result :=
        El.Truss_Global_Stiffness (2.0E8, 1.0E-2, [0.0, 0.0], [3.0, 4.0]);
   begin
      Show (K.Value (0, 0)); Show (K.Value (1, 1));
      Show (T.Value (0, 0)); Show (T.Value (0, 1));
   end;
   Put_Line ("-- group 2: loads on one member");
   declare
      Uniform : constant Fe.Results.Result := Fe.Fef_Uniform (-5.0, 4.0);
      Point : constant Fe.Results.Result := Fe.Fef_Point (-10.0, 2.0, 4.0);
      Hinge : constant Rl.Vector_Result :=
        Rl.Released_Fixed_End (4.0, Uniform.Value, N.Start);
   begin
      Show (Uniform.Value (1)); Show (Uniform.Value (2));
      Show (Point.Value (1)); Show (Point.Value (2));
      Show (Hinge.Value (2)); Show (Hinge.Value (5));
   end;
   Put_Line ("-- group 3: loads in other directions");
   declare
      L : constant Pj.Vector_Result := Pj.Local_Load (0.0, -5.0, [0.0, 0.0], [3.0, 4.0]);
      P : constant Pj.Vector_Result := Pj.Projected_Load (-5.0, [0.0, 0.0], [3.0, 4.0]);
   begin
      Show (L.Value (0)); Show (L.Value (1));
      Show (P.Value (0)); Show (P.Value (1));
   end;
   Put_Line ("-- group 4: solve");
   declare
      E1 : constant Error := Fr.Frame_Solve (Model, W, U, Rct);
      Out_Q : Fr.Force_Array (0 .. 0);
      E2 : constant Error := Fr.Member_End_Forces (Model, U, Out_Q);
   begin
      Put_Line (Status_Kind'Image (E1.Kind)); Put_Line (Status_Kind'Image (E2.Kind));
      Show (U (U'First + 4)); Show (Rct (Rct'First + 1));
      Show (Out_Q (0) (1)); Show (Out_Q (0) (2));
      Q (0) := Out_Q (0);
   end;
   Put_Line ("-- group 5: along a member");
   declare
      S : constant Dg.Forces_Results.Result := Dg.Section_Forces (Q (0), 0.0, 0.0, 4.0, 2.0);
      D : constant Dg.Deflection_Results.Result :=
        Dg.Section_Deflection ([0.0, 0.0, 0.0, 0.0, -0.01, 0.0], 2.0E8, 8.0E-5, 0.0, 4.0, 2.0);
   begin
      Show (S.Value (1)); Show (S.Value (2));
      Show (D.Value (1));
   end;
end Page_Example;
