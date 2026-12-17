generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Band with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   --  Row I of the lower band holds A[I][I-D] at I*(Bw+1)+D, zero based.
   --  Smallest Bw of the symmetric Count x Count row-major matrix A.
   --  Errors: invalid a if short. Bw is zero on error.
   function Half_Bandwidth
     (A : N.Real_Array; Count : Natural; Bw : out Natural) return Error;
   --  Copy the lower band of A into Band. Errors: invalid a or band if short.
   function Band_From_Dense
     (A : N.Real_Array; Count, Bw : Natural; Band : in out N.Real_Array)
      return Error;
   --  Solve A*x=b by banded LDL^T; the order is B'Length.
   --  Errors: invalid band if short; Unstable at the zero-based pivot.
   function Band_Ldlt_Solve
     (Band : in out N.Real_Array; Bw : Natural; B : in out N.Real_Array)
      return Error;
end Ricemath_Frame.Band;
