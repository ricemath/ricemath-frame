--  The helpers of the Rust Float trait that the functions use.

generic
   type Real is digits <>;
package Ricemath_Frame.Float_Helpers with
    SPARK_Mode => Off
    --  Float arithmetic and bit conversion are outside SPARK.
is
   function From_F64 (V : Long_Float) return Real;
   function To_F64 (X : Real) return Long_Float;
   function Abs_Of (X : Real) return Real;
   function Sqrt (X : Real) return Real;
   function Hypot (X, Y : Real) return Real;
   function Is_Finite (X : Real) return Boolean;
end Ricemath_Frame.Float_Helpers;
