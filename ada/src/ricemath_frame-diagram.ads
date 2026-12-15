with Ricemath_Frame.Element;
with Ricemath_Frame.Fixed_End;
with Ricemath_Frame.Varying;

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Diagram with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   --  Results are [axial, shear, moment] and [axial, transverse] values at x.
   package Forces_Results is new Value_Results (N.Vector_3);
   package Deflection_Results is new Value_Results (N.Vector_2);
   --  N=-(q0+n*x), V=q1+w*x, M=x*(q1+w*x/2)-q2. Units: force, length.
   --  Errors: q,w,n finite; l positive; x in [0,l], in order; No_Value.
   function Section_Forces
     (Q : N.Vector_6; W, Nl, L, X : Real) return Forces_Results.Result;
   --  Hermite interpolation of d plus the uniform-load part w/(24EI)*(x(l-x))^2.
   --  Units: length, force/length, force/length**2, length**4.
   --  Errors: d finite; e,i positive; w finite; l positive; x in [0,l].
   function Section_Deflection
     (D : N.Vector_6; E, I, W, L, X : Real) return Deflection_Results.Result;
   --  Point load p at a: shear and moment jump after a. Units: force, length.
   --  Errors: q,p finite; a >= 0; l positive and >= a; x in [0,l].
   function Section_Forces_Point
     (Q : N.Vector_6; P, A, L, X : Real) return Forces_Results.Result;
   --  Linear load w1 at a to w2 at b, integrated up to x. Units: force/length.
   --  Errors: q,w1,w2 finite; a >= 0; b > a; l positive and >= b; x in [0,l].
   function Section_Forces_Linear
     (Q : N.Vector_6; W1, W2, A, B, L, X : Real)
      return Forces_Results.Result;
   --  Couple m at a: the moment drops by m after a. Units: moment, length.
   --  Errors: q,m finite; l positive; a in [0,l]; then Section_Forces errors.
   function Section_Forces_Couple
     (Q : N.Vector_6; M, A, L, X : Real) return Forces_Results.Result;
   --  Section_Deflection plus the point-load part. Units: as Section_Deflection.
   --  Errors: d,e,i; Fef_Point errors; then Section_Deflection errors.
   function Section_Deflection_Point
     (D : N.Vector_6; E, I, P, A, L, X : Real)
      return Deflection_Results.Result;
   --  Section_Deflection plus the couple part. Units: as Section_Deflection.
   --  Errors: d,e,i; Fef_Couple errors; then Section_Deflection errors.
   function Section_Deflection_Couple
     (D : N.Vector_6; E, I, M, A, L, X : Real)
      return Deflection_Results.Result;
   --  Section_Deflection plus the linear-load part. Units: as above.
   --  Errors: d,e,i; Fef_Linear errors; then Section_Deflection errors.
   function Section_Deflection_Linear
     (D    : N.Vector_6;
      E, I : Real;
      Load : N.Linear_Load;
      L, X : Real) return Deflection_Results.Result;
private
   package El is new Element (Real, N);
   package Fe is new Fixed_End (Real, N);
   package Vr is new Varying (Real, N);
end Ricemath_Frame.Diagram;
