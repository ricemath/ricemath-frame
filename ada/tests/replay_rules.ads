--  The comparison rules of the Rust replay helper (tests/common/mod.rs).
package Replay_Rules is
   --  Err <= Bound, false for NaN.
   function Within (Err, Bound : Long_Float) return Boolean;
   function Unit (Eps, Scale, Tiny : Long_Float) return Long_Float;
   function Bound (K, Eps, Scale, Tiny : Long_Float) return Long_Float;
   --  Route O: |y - o| <= bound.
   function Route_O_Ok (Y, O, Bound : Long_Float) return Boolean;
   --  Route X: |y - x| <= bound + |x - o|.
   function Route_X_Ok (Y, X, O, Bound : Long_Float) return Boolean;
   --  Route P: no step against the direction, "up" or "down", larger than
   --  twice the larger bound of the two rows.
   function Mono_Ok
     (Direction                   : String;
      Prev_Y, Prev_Bound, Y, Bnd : Long_Float) return Boolean;
   --  Equal bits, or both NaN.
   function Same_Bits (A, B : Long_Float) return Boolean;
end Replay_Rules;
