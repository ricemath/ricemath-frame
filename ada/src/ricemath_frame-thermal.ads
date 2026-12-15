generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Thermal with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   package Results is new Value_Results (N.Vector_6);
   --  nn=E*A*(alpha*dt), mm=E*I*(alpha*dt_grad/depth); [nn,0,-mm,-nn,0,mm].
   --  Units: E force/length**2, A length**2, I length**4, depth length,
   --  alpha inverse temperature; dt and dt_grad temperature.
   --  Output units: force and moment.
   --  Errors: positive finite e,a,i; finite alpha,dt,dt_grad; positive finite
   --  depth, in order. No_Value for nonfinite force or moment.
   function Fef_Thermal
     (E, A, I, Alpha, Dt, Dt_Grad, Depth : Real) return Results.Result;
end Ricemath_Frame.Thermal;
