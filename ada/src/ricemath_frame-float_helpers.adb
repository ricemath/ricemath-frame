with Ricemath_Frame.Libm;

package body Ricemath_Frame.Float_Helpers
  with SPARK_Mode => Off
is
   Single : constant Boolean := Real'Machine_Mantissa = 24;

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));

   --  Clear the sign through the comparison; NaN stays NaN.
   function Abs_Of (X : Real) return Real
   is (if X < 0.0 or else (X = 0.0 and then 1.0 / X < 0.0) then -X else X);

   function Sqrt (X : Real) return Real is
   begin
      if Single then
         return Real (Libm.Sqrtf (Float (X)));
      end if;
      return Real (Libm.Sqrt (Long_Float (X)));
   end Sqrt;

   function Hypot (X, Y : Real) return Real is
   begin
      if Single then
         return Real (Libm.Hypotf (Float (X), Float (Y)));
      end if;
      return Real (Libm.Hypot (Long_Float (X), Long_Float (Y)));
   end Hypot;

   function Is_Finite (X : Real) return Boolean
   is (X = X and then X >= Real'First and then X <= Real'Last);
end Ricemath_Frame.Float_Helpers;
