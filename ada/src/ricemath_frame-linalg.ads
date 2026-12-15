generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Linalg with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   --  Solve A*x=b by LDL^T. Units must satisfy A*x=b. n is B'Length.
   --  Lower row-major A becomes L, D and upper L*D; B becomes x.
   --  Errors: invalid a if short; Unstable at zero-based pivot j unless
   --  D[j] > 1024*epsilon*original A[j,j]. NaN also fails this test.
   --  An error can leave partial factors in A; B is solved only on success.
   function Ldlt_Solve (A, B : in out N.Real_Array) return Error;
end Ricemath_Frame.Linalg;
