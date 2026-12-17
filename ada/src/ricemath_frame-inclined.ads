generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Inclined with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   --  Cos and Sin must be finite with cos^2 + sin^2 = 1 within 64 eps.
   type Matrix_3 is array (Natural range 0 .. 2) of N.Vector_3;
   --  The node rotation T. Errors: invalid cos. T is zero on error.
   function Inclined_Rotation
     (Cos, Sin : Real; T : out Matrix_3) return Error;
   --  Rotate node Node of the dense row-major system (order F'Length) and fix
   --  its local y dof. Errors: invalid cos, k (short) or node.
   function Inclined_Restrain
     (K, F : in out N.Real_Array; Node : Natural; Cos, Sin : Real)
      return Error;
   --  Rotate the local values of node Node in V back to global axes.
   --  Errors: invalid cos or node.
   function Inclined_Restore
     (V : in out N.Real_Array; Node : Natural; Cos, Sin : Real) return Error;
end Ricemath_Frame.Inclined;
