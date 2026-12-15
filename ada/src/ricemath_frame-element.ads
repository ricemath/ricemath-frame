with Ricemath_Frame.Float_Helpers;

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Element with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   package Helpers is new Float_Helpers (Real);
   type Matrix_6 is array (Natural range 0 .. 5, Natural range 0 .. 5) of Real;
   type Matrix_4 is array (Natural range 0 .. 3, Natural range 0 .. 3) of Real;
   package Matrix_6_Results is new Value_Results (Matrix_6);
   package Matrix_4_Results is new Value_Results (Matrix_4);
   --  EA/l, 12EI/l^3, 6EI/l^2, 4EI/l, 2EI/l in local axes.
   --  Units: consistent force and length. Errors: e,a,i,l invalid; overflow.
   function Frame_Local_Stiffness
     (E, A, I, L : Real) return Matrix_6_Results.Result;
   --  T' k T in global axes. Units: consistent force and length.
   --  Errors: e,a,i,start,end in order; coincident end; overflow.
   function Frame_Global_Stiffness
     (E, A, I : Real; Start, Finish : N.Vector_2)
      return Matrix_6_Results.Result;
   --  EA/l times direction products. Units: force/length.
   --  Errors: e,a,start,end in order; coincident end; overflow.
   function Truss_Global_Stiffness
     (E, A : Real; Start, Finish : N.Vector_2) return Matrix_4_Results.Result;
   --  q=36n/(30l), g=3n/30, h=4ln/30, h2=-ln/30; axial zero.
   --  Units: force and length; tension positive. Errors: n,l; overflow.
   function Frame_Local_Geometric_Stiffness
     (Force, L : Real) return Matrix_6_Results.Result;
   --  T' kg T. Units: force and length; tension positive.
   --  Errors: n,start,end; coincident end; nonfinite length or result.
   function Frame_Global_Geometric_Stiffness
     (Force : Real; Start, Finish : N.Vector_2) return Matrix_6_Results.Result;
   --  Shared mechanics builders. Units and errors follow the checked callers.
   type Parts_Array is array (0 .. 4) of Real;
   function Parts (E, A, I, L : Real) return Parts_Array;
   function Local_Matrix (P : Parts_Array) return Matrix_6;
   package Directions is new Value_Results (N.Vector_3);
   function Direction (Start, Finish : N.Vector_2) return Directions.Result;
   --  Shared ordered checks for subsequent mechanics packages.
   function Invalid (Name, Reason : String) return Error;
   function Finite (Name : String; X : Real) return Error;
   function Positive_Value (Name : String; X : Real) return Error;
   function Overflow return Error;
   function Failure (F : Error) return Matrix_6_Results.Result;
   function Checked (K : Matrix_6) return Matrix_6_Results.Result;
   function Section (E, A, I : Real) return Error;
   function Build
     (E, A, I, Force, L : Real;
      Start, Finish     : N.Vector_2;
      Geometric, Global : Boolean;
      Shear             : Boolean := False;
      G                 : Real := 1.0;
      A_Shear           : Real := 1.0) return Matrix_6_Results.Result;
end Ricemath_Frame.Element;
