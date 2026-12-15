with Ada.Unchecked_Conversion;

package body Ricemath_Frame.Libm
  with SPARK_Mode => Off  --  Float arithmetic and bit casts.
is
   use Interfaces;

   function To_U64 is new Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function To_U32 is new Ada.Unchecked_Conversion (Float, Unsigned_32);
   function To_F64 is new Ada.Unchecked_Conversion (Unsigned_64, Long_Float);
   function To_F32 is new Ada.Unchecked_Conversion (Unsigned_32, Float);

   function Bits (X : Long_Float) return Unsigned_64 is (To_U64 (X));
   function Bits (X : Float) return Unsigned_32 is (To_U32 (X));
   function From_Bits (B : Unsigned_64) return Long_Float is (To_F64 (B));
   function From_Bits (B : Unsigned_32) return Float is (To_F32 (B));

   --  U0.16 estimate of 1/sqrt(x); the index is one exponent bit and six
   --  significand bits.
   type Table_Type is array (0 .. 127) of Unsigned_32;
   Rsqrt_Tab : constant Table_Type :=
     [16#b451#, 16#b2f0#, 16#b196#, 16#b044#, 16#aef9#, 16#adb6#, 16#ac79#,
      16#ab43#, 16#aa14#, 16#a8eb#, 16#a7c8#, 16#a6aa#, 16#a592#, 16#a480#,
      16#a373#, 16#a26b#, 16#a168#, 16#a06a#, 16#9f70#, 16#9e7b#, 16#9d8a#,
      16#9c9d#, 16#9bb5#, 16#9ad1#, 16#99f0#, 16#9913#, 16#983a#, 16#9765#,
      16#9693#, 16#95c4#, 16#94f8#, 16#9430#, 16#936b#, 16#92a9#, 16#91ea#,
      16#912e#, 16#9075#, 16#8fbe#, 16#8f0a#, 16#8e59#, 16#8daa#, 16#8cfe#,
      16#8c54#, 16#8bac#, 16#8b07#, 16#8a64#, 16#89c4#, 16#8925#, 16#8889#,
      16#87ee#, 16#8756#, 16#86c0#, 16#862b#, 16#8599#, 16#8508#, 16#8479#,
      16#83ec#, 16#8361#, 16#82d8#, 16#8250#, 16#81c9#, 16#8145#, 16#80c2#,
      16#8040#, 16#ff02#, 16#fd0e#, 16#fb25#, 16#f947#, 16#f773#, 16#f5aa#,
      16#f3ea#, 16#f234#, 16#f087#, 16#eee3#, 16#ed47#, 16#ebb3#, 16#ea27#,
      16#e8a3#, 16#e727#, 16#e5b2#, 16#e443#, 16#e2dc#, 16#e17a#, 16#e020#,
      16#decb#, 16#dd7d#, 16#dc34#, 16#daf1#, 16#d9b3#, 16#d87b#, 16#d748#,
      16#d61a#, 16#d4f1#, 16#d3cd#, 16#d2ad#, 16#d192#, 16#d07b#, 16#cf69#,
      16#ce5b#, 16#cd51#, 16#cc4a#, 16#cb48#, 16#ca4a#, 16#c94f#, 16#c858#,
      16#c764#, 16#c674#, 16#c587#, 16#c49d#, 16#c3b7#, 16#c2d4#, 16#c1f4#,
      16#c116#, 16#c03c#, 16#bf65#, 16#be90#, 16#bdbe#, 16#bcef#, 16#bc23#,
      16#bb59#, 16#ba91#, 16#b9cc#, 16#b90a#, 16#b84a#, 16#b78c#, 16#b6d0#,
      16#b617#, 16#b560#];

   function Mulh32 (A, B : Unsigned_32) return Unsigned_32
   is (Unsigned_32 (Shift_Right (Unsigned_64 (A) * Unsigned_64 (B), 32)));

   function Mulh64 (A, B : Unsigned_64) return Unsigned_64;
   function Mulh64 (A, B : Unsigned_64) return Unsigned_64 is
      Mask : constant Unsigned_64 := 16#FFFF_FFFF#;
      Al   : constant Unsigned_64 := A and Mask;
      Ah   : constant Unsigned_64 := Shift_Right (A, 32);
      Bl   : constant Unsigned_64 := B and Mask;
      Bh   : constant Unsigned_64 := Shift_Right (B, 32);
      P0   : constant Unsigned_64 := Al * Bl;
      P1   : constant Unsigned_64 := Al * Bh;
      P2   : constant Unsigned_64 := Ah * Bl;
      P3   : constant Unsigned_64 := Ah * Bh;
      Mid  : constant Unsigned_64 :=
        Shift_Right (P0, 32) + (P1 and Mask) + (P2 and Mask);
   begin
      return
        P3 + Shift_Right (P1, 32) + Shift_Right (P2, 32)
        + Shift_Right (Mid, 32);
   end Mulh64;

   --  Goldschmidt iterations as in libm: R approaches 1/sqrt(m), S sqrt(m).
   generic
      type Word is mod <>;
      Word_Bits : Positive;
      with function Mulh (A, B : Word) return Word;
   procedure Goldschmidt
     (R, S : in out Word; Count : Natural; Final_Set : Boolean);

   procedure Goldschmidt
     (R, S : in out Word; Count : Natural; Final_Set : Boolean)
   is
      Three : constant Word := 3 * 2**(Word_Bits - 2);
      U     : Word := R;
   begin
      for I in 0 .. Count - 1 loop
         S := Mulh (S, U);
         if I > 0 and then (not Final_Set or else I + 1 < Count) then
            S := S * 2;
         end if;
         U := Three - Mulh (S, R);
         R := Mulh (R, U) * 2;
      end loop;
   end Goldschmidt;

   procedure Gold32 is new Goldschmidt (Unsigned_32, 32, Mulh32);
   procedure Gold64 is new Goldschmidt (Unsigned_64, 64, Mulh64);

   --  The last step of libm adds a tiny value to y only to raise the
   --  inexact flag; it never changes y in round to nearest, so it is omitted.
   function Sqrt (X : Long_Float) return Long_Float is
      Exp_Mask : constant Unsigned_64 := 16#7FF0_0000_0000_0000#;
      Sig_Mask : constant Unsigned_64 := 16#000F_FFFF_FFFF_FFFF#;
      Implicit : constant Unsigned_64 := 16#0010_0000_0000_0000#;
      Ix       : Unsigned_64 := To_U64 (X);
      Top      : Unsigned_32 := Unsigned_32 (Shift_Right (Ix, 52));
   begin
      if Top - 1 >= 16#7FF# - 1 then
         if Shift_Left (Ix, 1) = 0 or else Ix = Exp_Mask then
            return X;
         elsif Ix > Exp_Mask then
            return To_F64 (16#7FF8_0000_0000_0000#);
         end if;
         --  Normalise a subnormal by 2**52.
         Ix := To_U64 (X * To_F64 (Shift_Left (Unsigned_64 (52 + 1023), 52)));
         Top := Unsigned_32 (Shift_Right (Ix, 52)) - 52;
      end if;
      declare
         M_U2 : Unsigned_64 := Shift_Left (Ix or Implicit, 11);
         E    : Unsigned_32 := Top;
         I    : constant Natural := Natural (Shift_Right (Ix, 46) and 16#7F#);
         R2   : Unsigned_32 := Shift_Left (Rsqrt_Tab (I), 16);
         S2   : Unsigned_32;
         R    : Unsigned_64;
         S    : Unsigned_64;
         M    : Unsigned_64;
         D0   : Unsigned_64;
         D1   : Unsigned_64;
      begin
         if (E and 1) /= 0 then
            M_U2 := Shift_Right (M_U2, 1);
         end if;
         S2 := Unsigned_32 (Shift_Right (M_U2, 32));
         E := Shift_Right (E + 16#3FF#, 1);
         Gold32 (R2, S2, 2, False);
         R := Shift_Left (Unsigned_64 (R2), 32);
         S := M_U2;
         Gold64 (R, S, 2, True);
         M := Shift_Right (S, 9);
         D0 := Shift_Left (M_U2, 42) - M * M;
         D1 := M - D0;
         M := (M + Shift_Right (D1, 63)) and Sig_Mask;
         return To_F64 (M or Shift_Left (Unsigned_64 (E), 52));
      end;
   end Sqrt;

   function Sqrtf (X : Float) return Float is
      Exp_Mask : constant Unsigned_32 := 16#7F80_0000#;
      Exp_Lsb  : constant Unsigned_32 := 16#0080_0000#;
      Ix       : Unsigned_32 := To_U32 (X);
   begin
      if Ix - Exp_Lsb >= Exp_Mask - Exp_Lsb then
         if Shift_Left (Ix, 1) = 0 or else Ix = Exp_Mask then
            return X;
         elsif Ix > Exp_Mask then
            return To_F32 (16#7FC0_0000#);
         end if;
         --  Normalise a subnormal by 2**23.
         Ix := To_U32 (X * To_F32 (Shift_Left (Unsigned_32 (23 + 127), 23)));
         Ix := Ix - Shift_Left (Unsigned_32 (23), 23);
      end if;
      declare
         Even : constant Boolean := (Ix and Exp_Lsb) /= 0;
         E    : Unsigned_32 := Shift_Right (Ix, 1);
         M1   : constant Unsigned_32 := Shift_Left (Ix, 8) or 16#8000_0000#;
         M0   : constant Unsigned_32 :=
           Shift_Left (Ix, 7) and not 16#8000_0000#;
         M_U2 : constant Unsigned_32 := (if Even then M0 else M1);
         I    : constant Natural := Natural (Shift_Right (Ix, 17) and 16#7F#);
         R    : Unsigned_32 := Shift_Left (Rsqrt_Tab (I), 16);
         S    : Unsigned_32 := M_U2;
         M    : Unsigned_32;
         D0   : Unsigned_32;
         D1   : Unsigned_32;
      begin
         E := (E + Shift_Right (Exp_Mask xor 16#4000_0000#, 1)) and Exp_Mask;
         Gold32 (R, S, 3, True);
         M := Shift_Right (S, 6);
         D0 := Shift_Left (M_U2, 16) - M * M;
         D1 := M - D0;
         M := (M + Shift_Right (D1, 31)) and 16#007F_FFFF#;
         return To_F32 (M or E);
      end;
   end Sqrtf;

   procedure Sq (V : Long_Float; Hi, Lo : out Long_Float);
   procedure Sq (V : Long_Float; Hi, Lo : out Long_Float) is
      Split : constant Long_Float := 134_217_728.0 + 1.0;
      Vc    : constant Long_Float := V * Split;
      Vh    : constant Long_Float := (V - Vc) + Vc;
      Vl    : constant Long_Float := V - Vh;
   begin
      Hi := V * V;
      Lo := (((Vh * Vh) - Hi) + ((2.0 * Vh) * Vl)) + (Vl * Vl);
   end Sq;

   function Hypot (X, Y : Long_Float) return Long_Float is
      X1p700  : constant Long_Float := To_F64 (16#6BB0_0000_0000_0000#);
      X1p_700 : constant Long_Float := To_F64 (16#1430_0000_0000_0000#);
      Uxi     : Unsigned_64 := To_U64 (X) and 16#7FFF_FFFF_FFFF_FFFF#;
      Uyi     : Unsigned_64 := To_U64 (Y) and 16#7FFF_FFFF_FFFF_FFFF#;
   begin
      if Uxi < Uyi then
         declare
            T : constant Unsigned_64 := Uxi;
         begin
            Uxi := Uyi;
            Uyi := T;
         end;
      end if;
      declare
         Ex : constant Integer := Integer (Shift_Right (Uxi, 52));
         Ey : constant Integer := Integer (Shift_Right (Uyi, 52));
         Ax : Long_Float := To_F64 (Uxi);
         Ay : Long_Float := To_F64 (Uyi);
         Z  : Long_Float := 1.0;
         Hx : Long_Float;
         Lx : Long_Float;
         Hy : Long_Float;
         Ly : Long_Float;
      begin
         if Ey = 16#7FF# then
            return Ay;
         elsif Ex = 16#7FF# or else Uyi = 0 then
            return Ax;
         elsif Ex - Ey > 64 then
            return Ax + Ay;
         end if;
         if Ex > 16#3FF# + 510 then
            Z := X1p700;
            Ax := Ax * X1p_700;
            Ay := Ay * X1p_700;
         elsif Ey < 16#3FF# - 450 then
            Z := X1p_700;
            Ax := Ax * X1p700;
            Ay := Ay * X1p700;
         end if;
         Sq (Ax, Hx, Lx);
         Sq (Ay, Hy, Ly);
         return Z * Sqrt (((Ly + Lx) + Hy) + Hx);
      end;
   end Hypot;

   function Hypotf (X, Y : Float) return Float is
      X1p90  : constant Float := To_F32 (16#6C80_0000#);
      X1p_90 : constant Float := To_F32 (16#1280_0000#);
      Uxi    : Unsigned_32 := To_U32 (X) and 16#7FFF_FFFF#;
      Uyi    : Unsigned_32 := To_U32 (Y) and 16#7FFF_FFFF#;
   begin
      if Uxi < Uyi then
         declare
            T : constant Unsigned_32 := Uxi;
         begin
            Uxi := Uyi;
            Uyi := T;
         end;
      end if;
      declare
         Ax : Float := To_F32 (Uxi);
         Ay : Float := To_F32 (Uyi);
         Z  : Float := 1.0;
         Wx : Long_Float;
         Wy : Long_Float;
      begin
         if Uyi = Shift_Left (16#FF#, 23) then
            return Ay;
         elsif Uxi >= Shift_Left (16#FF#, 23)
           or else Uyi = 0
           or else Uxi - Uyi >= Shift_Left (25, 23)
         then
            return Ax + Ay;
         end if;
         if Uxi >= Shift_Left (16#7F# + 60, 23) then
            Z := X1p90;
            Ax := Ax * X1p_90;
            Ay := Ay * X1p_90;
         elsif Uyi < Shift_Left (16#7F# - 60, 23) then
            Z := X1p_90;
            Ax := Ax * X1p90;
            Ay := Ay * X1p90;
         end if;
         Wx := Long_Float (Ax);
         Wy := Long_Float (Ay);
         return Z * Sqrtf (Float ((Wx * Wx) + (Wy * Wy)));
      end;
   end Hypotf;
end Ricemath_Frame.Libm;
