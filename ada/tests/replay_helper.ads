--  Test code: the comparison rules of tests/common/ (the replay helper).
with Fixture_Reader;

package Replay_Helper is
   --  err <= bound; false for NaN, as in tests/common/.
   function Within (Err, Bound : Long_Float) return Boolean is
     (Err <= Bound);

   --  The bound of a row: k * (eps * scale + tiny).
   function Bound
     (Row : Fixture_Reader.Row; Eps, Tiny : Long_Float) return Long_Float is
     (Row.K * (Eps * Row.Scale + Tiny));

   --  Route O: |y - o| <= bound; equal bits are always accepted.
   function Accepts
     (Row : Fixture_Reader.Row; Y, Eps, Tiny : Long_Float) return Boolean;

   --  Route X: |y - x| <= bound + |x - o|, for a row that has an x.
   function Accepts_X
     (Row : Fixture_Reader.Row; Y, Eps, Tiny : Long_Float) return Boolean;

   function Same_Bits (A, B : Long_Float) return Boolean;
end Replay_Helper;
