with Ricemath_Frame.Element;

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Fixed_End with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   package Results is new Value_Results (N.Vector_6);
   --  V=-wl/2, M=wl^2/12. Units: force/length and length.
   --  Errors: w finite, l positive, then nonfinite result.
   function Fef_Uniform (W, L : Real) return Results.Result;
   --  Integral of -w times cubic Hermite shapes over [a,b].
   --  Units: force/length and length. Errors: w,l,a,b, then overflow.
   function Fef_Partial_Uniform (W, A, B, L : Real) return Results.Result;
   --  -p times factored Hermite shapes at a/l. Units: force and length.
   --  Errors: p finite, l positive, a in [0,l], then overflow.
   function Fef_Point (P, A, L : Real) return Results.Result;
   --  -m times shape derivatives at a/l. Units: moment and length.
   --  Errors: m finite, l positive, a in [0,l], then overflow.
   function Fef_Couple (M, A, L : Real) return Results.Result;
private
   package E is new Element (Real, N);
end Ricemath_Frame.Fixed_End;
