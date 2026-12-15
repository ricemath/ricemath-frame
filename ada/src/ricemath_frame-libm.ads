--  Ports of the libm functions that the Rust Float trait calls.
--  The hypot and hypotf code follows libm 0.2.16 (Cargo.lock), which is
--  derived from musl libc: Copyright (c) 2005-2020 Rich Felker, and others,
--  MIT licence. The libm crate itself is MIT licensed.

package Ricemath_Frame.Libm
  with
    SPARK_Mode => Off
    --  Float arithmetic and bit conversion are outside SPARK.
is
   function Hypot (X, Y : Long_Float) return Long_Float;
   function Hypotf (X, Y : Float) return Float;
   --  The square root is correctly rounded; a negative value gives NaN.
   function Sqrt (X : Long_Float) return Long_Float;
   function Sqrtf (X : Float) return Float;
end Ricemath_Frame.Libm;
