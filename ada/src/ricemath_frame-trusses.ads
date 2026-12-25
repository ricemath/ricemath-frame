with Ricemath_Frame.Element;

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Trusses with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   --  N=E*(A/l)*(c*du+s*dv), tension positive. Units: force and length.
   --  Errors: model, disp length, out length; No_Value for nonfinite force.
   function Bar_Forces
     (Item : N.Truss; U : N.Real_Array; Output : in out N.Real_Array)
      return Error;
   --  N=Bar_Forces-E*A*strain; strain is dimensionless, elongation positive.
   --  Units: force and length. Errors: model, strain length and finiteness,
   --  disp length, out length, then nonfinite base or corrected forces.
   function Bar_Forces_Imposed
     (Item : N.Truss; Strain, U : N.Real_Array; Output : in out N.Real_Array)
      return Error;
   --  Solves K_ff d_f = F_f - K_fs d_s with loads EA*strain on the bars.
   --  Strain: one finite value per bar, elongation positive. Presc: one finite
   --  value per dof; only fixed dofs may move. Zero inputs match the plain
   --  solve bit for bit. Units: force and length. W needs n*(n+1) values.
   --  Errors: model, strain, prescribed, work, disp, react in order; global
   --  unstable pivot; No_Value for nonfinite results.
   function Truss_Solve_Imposed
     (Item      : N.Truss;
      Strain    : N.Real_Array;
      Presc     : N.Real_Array;
      W, U, Rct : in out N.Real_Array) return Error;
   --  Solves K u = P and recovers the reactions: the imposed solve with zero
   --  strain and zero prescribed displacement. Same errors and units.
   function Truss_Solve
     (Item : N.Truss; W, U, Rct : in out N.Real_Array) return Error;
private
   package El is new Element (Real, N);
   function Axial
     (Item : N.Truss; B : N.Bar; U : N.Real_Array; Strain : Real)
      return El.Directions.Result;
end Ricemath_Frame.Trusses;
