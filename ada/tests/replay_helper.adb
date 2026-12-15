with Interfaces;
with Ada.Unchecked_Conversion;

package body Replay_Helper is
   use type Interfaces.Unsigned_64;

   function Bits is new Ada.Unchecked_Conversion
     (Long_Float, Interfaces.Unsigned_64);

   function Same_Bits (A, B : Long_Float) return Boolean is
     (Bits (A) = Bits (B));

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
