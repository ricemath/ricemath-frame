with Ricemath_Frame.Element;
with Ricemath_Frame.Fixed_End;
with Ricemath_Frame.Varying;

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Diagram with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   --  Results are [axial, shear, moment] and [axial, transverse] values at x.
   --  All inputs and results use one consistent unit system. Forces use
   --  force units; moments use force*length; displacements use length.
   --  Every function returns No_Value if any result is not finite.
   package Forces_Results is new Value_Results (N.Vector_3);
   package Deflection_Results is new Value_Results (N.Vector_2);
   --  N=-(q0+n*x), V=q1+w*x, M=x*(q1+w*x/2)-q2. Units: force, length.
   --  Errors: q,w,n finite; l positive; x in [0,l], in order; No_Value.
   function Section_Forces
     (Q : N.Vector_6; W, Nl, L, X : Real) return Forces_Results.Result;
   --  Hermite interpolation of d plus the load part w/(24EI)*(x(l-x))^2.
   --  Units: length, force/length, force/length**2, length**4.
   --  Errors: d finite; e,i positive; w finite; l positive; x in [0,l].
   function Section_Deflection
     (D : N.Vector_6; E, I, W, L, X : Real) return Deflection_Results.Result;
   --  N=-q0, V=q1+r, M=x*q1-q2+mw. For x>a, r=p and mw=p*(x-a);
   --  otherwise both are zero. Units: p force; a,l,x length.
   --  Errors: q,p finite; a >= 0; l positive and >= a; x in [0,l].
   function Section_Forces_Point
     (Q : N.Vector_6; P, A, L, X : Real) return Forces_Results.Result;
   --  t=0 for x<=a, else min(x,b)-a; wx=w1+(w2-w1)*t/(b-a).
   --  r=t*(w1+wx)/2; mw=t*t*(2*w1+wx)/6+(x-a-t)*r.
   --  Result: [-q0,q1+r,x*q1-q2+mw]. Units: w1,w2 force/length;
   --  a,b,l,x length.
   --  Errors: q,w1,w2 finite; a >= 0; b > a; l positive and >= b; x in [0,l].
   function Section_Forces_Linear
     (Q : N.Vector_6; W1, W2, A, B, L, X : Real) return Forces_Results.Result;
   --  Couple m at a: the moment drops by m after a. Units: moment, length.
   --  Errors: q,m finite; l positive; a in [0,l]; then Section_Forces errors.
   function Section_Forces_Couple
     (Q : N.Vector_6; M, A, L, X : Real) return Forces_Results.Result;
   --  Add [J+p*z**3/6]/e/i to the transverse Hermite value for 0<x<l,
   --  with J=x*x*(-q2/2+q1*x/6), q=Fef_Point, z=max(x-a,0).
   --  Units: p force; d translations length and rotations dimensionless;
   --  e force/length**2; i length**4; a,l,x length.
   --  Errors: d,e,i; Fef_Point errors; then Section_Deflection errors.
   function Section_Deflection_Point
     (D : N.Vector_6; E, I, P, A, L, X : Real)
      return Deflection_Results.Result;
   --  Add [J-m*z*z/2]/e/i for 0<x<l, with J as above, q=Fef_Couple
   --  and z=max(x-a,0). Units: as above; m force*length.
   --  Errors: d,e,i; Fef_Couple errors; then Section_Deflection errors.
   function Section_Deflection_Couple
     (D : N.Vector_6; E, I, M, A, L, X : Real)
      return Deflection_Results.Result;
   --  Add [J+za**4*(w1/24+s*za/120)-zb**4*(w2/24+s*zb/120)]/e/i
   --  for 0<x<l. Here q=Fef_Linear, s=(w2-w1)/(b-a), za=max(x-a,0),
   --  zb=max(x-b,0), and J is as above. Units: w1,w2 force/length;
   --  a,b,l,x length; d,e,i as above.
   --  Errors: d,e,i; Fef_Linear errors; then Section_Deflection errors.
   function Section_Deflection_Linear
     (D : N.Vector_6; E, I : Real; Load : N.Linear_Load; L, X : Real)
      return Deflection_Results.Result;
private
   package El is new Element (Real, N);
   package Fe is new Fixed_End (Real, N);
   package Vr is new Varying (Real, N);
end Ricemath_Frame.Diagram;
