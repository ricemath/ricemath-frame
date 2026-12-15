with Interfaces;
with Ricemath_Frame.Libm;

package body Replay_Helper is
   use type Interfaces.Unsigned_64;

   function Same_Bits (A, B : Long_Float) return Boolean is
     (Ricemath_Frame.Libm.Bits (A) = Ricemath_Frame.Libm.Bits (B));

   function Accepts
     (Row : Fixture_Reader.Row; Y, Eps, Tiny : Long_Float) return Boolean is
     (Same_Bits (Y, Row.O)
      or else Within (abs (Y - Row.O), Bound (Row, Eps, Tiny)));

   function Accepts_X
     (Row : Fixture_Reader.Row; Y, Eps, Tiny : Long_Float) return Boolean is
     (not Row.Has_X
      or else Within
                (abs (Y - Row.X),
                 Bound (Row, Eps, Tiny) + abs (Row.X - Row.O)));
end Replay_Helper;
