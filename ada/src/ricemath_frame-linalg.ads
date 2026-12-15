generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Linalg with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   --  Solve A*x=b by LDL^T. Units must satisfy A*x=b. n is B'Length.
   --  Read lower row-major A only. Write L below, D on, and L*D above
   --  the diagonal; overwrite B with x. Array origins may be nonzero.
   --  Errors: invalid a if short; Unstable at zero-based pivot j unless
   --  D[j] > 1024*epsilon*original A[j,j]. NaN also fails this test.
   function Ldlt_Solve (A, B : in out N.Real_Array) return Error;
end Ricemath_Frame.Linalg;
