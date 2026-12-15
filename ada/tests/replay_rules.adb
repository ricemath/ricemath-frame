package body Replay_Rules is
   function Within (Err, Bound : Long_Float) return Boolean
   is (Err <= Bound);

   function Unit (Eps, Scale, Tiny : Long_Float) return Long_Float
   is (Eps * Scale + Tiny);

   function Bound (K, Eps, Scale, Tiny : Long_Float) return Long_Float
   is (K * Unit (Eps, Scale, Tiny));

   function Route_O_Ok (Y, O, Bound : Long_Float) return Boolean
   is (Within (abs (Y - O), Bound));

   function Route_X_Ok (Y, X, O, Bound : Long_Float) return Boolean
   is (Within (abs (Y - X), Bound + abs (X - O)));

   function Mono_Ok
     (Direction                   : String;
      Prev_Y, Prev_Bound, Y, Bnd : Long_Float) return Boolean
   is (Within
         (-(if Direction = "up" then Y - Prev_Y else Prev_Y - Y),
          2.0 * Long_Float'Max (Bnd, Prev_Bound)));

   function Same_Bits (A, B : Long_Float) return Boolean
   is ((A /= A and then B /= B) or else (A = B and then 1.0 / A = 1.0 / B));
end Replay_Rules;
