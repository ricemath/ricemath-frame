with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Frame;
with Ricemath_Frame.Element;
with Ricemath_Frame.Frames;

package body Doc_Example is
   use Ricemath_Frame;
   package N renames Ricemath_Frame.Float64;
   package F is new Ricemath_Frame.Frames (Long_Float, N);
   package E is new Ricemath_Frame.Element (Long_Float, N);

   function Image (X : Long_Float) return String;
   function Image (X : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Text, X, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Image;

   function Output return String is
      Nodes   : aliased N.Node_Array := [[0.0, 0.0], [4.0, 0.0]];
      Members : aliased N.Member_Array :=
        [(0, 1, 200.0E6, 0.004, 8.0E-5, N.Neither)];
      Fixed   : aliased N.Support_Array :=
        [(0, [True, True, True], [0.0, 0.0, 0.0])];
      Loads   : aliased N.Nodal_Load_Array := [(1, [0.0, -10.0, 0.0])];
      None    : aliased N.Member_Load_Array := [1 .. 0 => <>];
      Model   : constant N.Frame :=
        (Nodes'Unchecked_Access,
         Members'Unchecked_Access,
         Fixed'Unchecked_Access,
         Loads'Unchecked_Access,
         None'Unchecked_Access);
      Work    : N.Real_Array (1 .. 42) := [others => 0.0];
      U, R    : N.Real_Array (1 .. 6) := [others => 0.0];
      Fault   : constant Error := F.Frame_Solve (Model, Work, U, R);
      K       : constant E.Matrix_6_Results.Result :=
        E.Frame_Local_Stiffness (200.0E6, 0.004, 8.0E-5, 4.0);
      Bad     : constant E.Matrix_6_Results.Result :=
        E.Frame_Local_Stiffness (0.0, 0.004, 8.0E-5, 4.0);
      LF      : constant Character := ASCII.LF;
   begin
      if Fault.Kind /= Success or else K.Kind /= Success then
         return "unexpected failure" & LF;
      end if;
      return
        "tip deflection uy: " & Image (U (5)) & LF
        & "support reaction ry: " & Image (R (2)) & LF
        & "local stiffness k(0,0): " & Image (K.Value (0, 0)) & LF
        & "bad input: " & Display (Bad.Fault) & LF;
   end Output;
end Doc_Example;
