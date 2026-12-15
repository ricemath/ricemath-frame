with Ricemath_Frame.Element;

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Projection with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   package Results is new Value_Results (N.Vector_2);
   subtype Vector_Result is Results.Result;
   --  [c*qx+s*qy, c*qy-s*qx]. Units: force per member length.
   --  Errors: qx,qy,start,end finite; distinct points; nonfinite result.
   function Local_Load
     (Qx, Qy : Real; Start, Finish : N.Vector_2) return Vector_Result;
   --  w=qy*abs(c); [s*w,c*w]. Units: force per horizontal length in,
   --  force per member length out. Errors: qy,start,end; nonfinite result.
   function Projected_Load
     (Qy : Real; Start, Finish : N.Vector_2) return Vector_Result;
private
   package E is new Element (Real, N);
end Ricemath_Frame.Projection;
