with Ricemath_Frame.Element;

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Varying with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   package Results is new Value_Results (N.Vector_6);
   --  Three-point Gauss integral of -load times the Hermite shapes over
   --  [a,b]; the load is w1 at a and w2 at b. Units: force/length and length.
   --  Errors: w1,w2 finite; l positive; a >= 0; b with a < b <= l, in order.
   --  No_Value for a nonfinite entry.
   function Fef_Linear (W1, W2, A, B, L : Real) return Results.Result;
   --  v=-(n*l)/2 at both ends, in axial entries. Units: force/length, length.
   --  Errors: n finite, l positive, in order. No_Value for nonfinite entry.
   function Fef_Axial_Uniform (N_Load, L : Real) return Results.Result;
   --  -p*((l-a)/l) and -p*(a/l) in axial entries. Units: force and length.
   --  Errors: p finite, l positive, a in [0,l], in order. No_Value for a
   --  nonfinite entry.
   function Fef_Axial_Point (P, A, L : Real) return Results.Result;
private
   package El is new Element (Real, N);
end Ricemath_Frame.Varying;
