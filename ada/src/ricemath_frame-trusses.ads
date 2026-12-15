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
private
   package El is new Element (Real, N);
   function Axial
     (Item : N.Truss; B : N.Bar; U : N.Real_Array; Strain : Real)
      return El.Directions.Result;
end Ricemath_Frame.Trusses;
