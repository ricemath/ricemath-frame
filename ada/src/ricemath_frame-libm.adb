with Ada.Numerics.Elementary_Functions;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Unchecked_Conversion;
with Interfaces; use Interfaces;

package body Ricemath_Frame.Libm
  with SPARK_Mode => Off
is
   function To_Bits is new Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Unsigned_64, Long_Float);
   function To_Bits32 is new Ada.Unchecked_Conversion (Float, Unsigned_32);
   function From_Bits32 is new Ada.Unchecked_Conversion (Unsigned_32, Float);

   Quiet_Nan   : constant Long_Float := From_Bits (16#7FF8_0000_0000_0000#);
   Quiet_Nan32 : constant Float := From_Bits32 (16#7FC0_0000#);

   function Sqrt (X : Long_Float) return Long_Float is
   begin
      if X < 0.0 then
         return Quiet_Nan;
      end if;
      return Ada.Numerics.Long_Elementary_Functions.Sqrt (X);
   end Sqrt;

   function Sqrtf (X : Float) return Float is
   begin
      if X < 0.0 then
         return Quiet_Nan32;
      end if;
      return Ada.Numerics.Elementary_Functions.Sqrt (X);
   end Sqrtf;

   --  The product x * x as a high part and the exact error of that part.
   procedure Square (X : Long_Float; Hi, Lo : out Long_Float);
   procedure Square (X : Long_Float; Hi, Lo : out Long_Float) is
      Split : constant Long_Float := 134217728.0 + 1.0;
      Xc    : constant Long_Float := X * Split;
      Xh    : constant Long_Float := X - Xc + Xc;
      Xl    : constant Long_Float := X - Xh;
   begin
      Hi := X * X;
      Lo := Xh * Xh - Hi + 2.0 * Xh * Xl + Xl * Xl;
   end Square;

   function Hypot (X, Y : Long_Float) return Long_Float is
      X1p700         : constant Long_Float :=
        From_Bits (16#6BB0_0000_0000_0000#);
      X1p_700        : constant Long_Float :=
        From_Bits (16#1430_0000_0000_0000#);
      Mask           : constant Unsigned_64 := 16#7FFF_FFFF_FFFF_FFFF#;
      Uxi            : Unsigned_64 := To_Bits (X) and Mask;
      Uyi            : Unsigned_64 := To_Bits (Y) and Mask;
      Ux, Uy         : Long_Float;
      Ex, Ey         : Integer;
      Z              : Long_Float := 1.0;
      Hx, Lx, Hy, Ly : Long_Float;
      Tmp            : Unsigned_64;
   begin
      --  Arrange |x| >= |y|.
      if Uxi < Uyi then
         Tmp := Uxi;
         Uxi := Uyi;
         Uyi := Tmp;
      end if;
      Ex := Integer (Shift_Right (Uxi, 52));
      Ey := Integer (Shift_Right (Uyi, 52));
      Ux := From_Bits (Uxi);
      Uy := From_Bits (Uyi);
      if Ey = 16#7FF# then
         return Uy;
      end if;
      if Ex = 16#7FF# or else Uyi = 0 then
         return Ux;
      end if;
      if Ex - Ey > 64 then
         return Ux + Uy;
      end if;
      if Ex > 16#3FF# + 510 then
         Z := X1p700;
         Ux := Ux * X1p_700;
         Uy := Uy * X1p_700;
      elsif Ey < 16#3FF# - 450 then
         Z := X1p_700;
         Ux := Ux * X1p700;
         Uy := Uy * X1p700;
      end if;
      Square (Ux, Hx, Lx);
      Square (Uy, Hy, Ly);
      return Z * Sqrt (Ly + Lx + Hy + Hx);
   end Hypot;

   function Hypotf (X, Y : Float) return Float is
      X1p90  : constant Float := From_Bits32 (16#6C80_0000#);
      X1p_90 : constant Float := From_Bits32 (16#1280_0000#);
      Mask   : constant Unsigned_32 := 16#7FFF_FFFF#;
      Inf    : constant Unsigned_32 := 16#FF# * 2**23;
      Uxi    : Unsigned_32 := To_Bits32 (X) and Mask;
      Uyi    : Unsigned_32 := To_Bits32 (Y) and Mask;
      Ux, Uy : Float;
      Z      : Float := 1.0;
      Tmp    : Unsigned_32;
      Wide   : Long_Float;
   begin
      if Uxi < Uyi then
         Tmp := Uxi;
         Uxi := Uyi;
         Uyi := Tmp;
      end if;
      Ux := From_Bits32 (Uxi);
      Uy := From_Bits32 (Uyi);
      if Uyi = Inf then
         return Uy;
      end if;
      if Uxi >= Inf or else Uyi = 0 or else Uxi - Uyi >= 25 * 2**23 then
         return Ux + Uy;
      end if;
      if Uxi >= (16#7F# + 60) * 2**23 then
         Z := X1p90;
         Ux := Ux * X1p_90;
         Uy := Uy * X1p_90;
      elsif Uyi < (16#7F# - 60) * 2**23 then
         Z := X1p_90;
         Ux := Ux * X1p90;
         Uy := Uy * X1p90;
      end if;
      Wide :=
        Long_Float (Ux) * Long_Float (Ux) + Long_Float (Uy) * Long_Float (Uy);
      return Z * Sqrtf (Float (Wide));
   end Hypotf;
end Ricemath_Frame.Libm;
