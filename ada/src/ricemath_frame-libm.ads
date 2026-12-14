--  Ports of sqrt, sqrtf, hypot and hypotf from the Rust crate libm 0.2.16.
--  sqrt is MIT licensed (origin: musl src/math/sqrt.c, Rust port by TG);
--  hypot and hypotf are MIT licensed (origin: musl src/math/hypot.c and
--  hypotf.c, Copyright (c) 2005-2020 Rich Felker and others).
with Interfaces;

package Ricemath_Frame.Libm
  with SPARK_Mode => Off  --  Float arithmetic and bit casts.
is
   function Bits (X : Long_Float) return Interfaces.Unsigned_64;
   function Bits (X : Float) return Interfaces.Unsigned_32;
   function From_Bits (B : Interfaces.Unsigned_64) return Long_Float;
   function From_Bits (B : Interfaces.Unsigned_32) return Float;

   function Sqrt (X : Long_Float) return Long_Float;
   function Sqrtf (X : Float) return Float;
   function Hypot (X, Y : Long_Float) return Long_Float;
   function Hypotf (X, Y : Float) return Float;
end Ricemath_Frame.Libm;
