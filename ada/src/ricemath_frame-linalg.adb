with Ricemath_Frame.Float_Helpers;

package body Ricemath_Frame.Linalg is
   package H is new Ricemath_Frame.Float_Helpers (Real);

   function Ldlt_Solve (A, B : in out N.Real_Array) return Error is
      Count   : constant Natural := B'Length;
      Limit   : constant Real := N.Pivot_Ulps * N.Epsilon;
      D, S, V : Real;
      Reason  : constant String := "must hold at least n * n values";
      Finite  : constant String := "must be finite";
   begin
      if Count > 0 and then Count > A'Length / Count then
         return (Invalid_Input, 1, Reason'Length, "a", Reason);
      end if;
      for I in B'Range loop
         if not H.Is_Finite (B (I)) then
            return (Invalid_Input, 1, Finite'Length, "b", Finite);
         end if;
      end loop;
      for J in 0 .. Integer (Count) - 1 loop
         D := A (A'First + J * Count + J);
         for K in 0 .. J - 1 loop
            V := A (A'First + J * Count + K) * A (A'First + K * Count + K);
            A (A'First + K * Count + J) := V;
            D := D - A (A'First + J * Count + K) * V;
         end loop;
         if not (D > Limit * A (A'First + J * Count + J)) then
            return (Unstable, 0, 0, J);
         end if;
         A (A'First + J * Count + J) := D;
         for I in J + 1 .. Integer (Count) - 1 loop
            S := A (A'First + I * Count + J);
            for K in 0 .. J - 1 loop
               S :=
                 S - A (A'First + I * Count + K) * A (A'First + K * Count + J);
            end loop;
            A (A'First + I * Count + J) := S / D;
         end loop;
      end loop;
      for I in 0 .. Integer (Count) - 1 loop
         S := B (B'First + I);
         for K in 0 .. I - 1 loop
            S := S - A (A'First + I * Count + K) * B (B'First + K);
         end loop;
         B (B'First + I) := S;
      end loop;
      for I in reverse 0 .. Integer (Count) - 1 loop
         S := B (B'First + I) / A (A'First + I * Count + I);
         for K in I + 1 .. Integer (Count) - 1 loop
            S := S - A (A'First + K * Count + I) * B (B'First + K);
         end loop;
         B (B'First + I) := S;
      end loop;
      for I in B'Range loop
         if not H.Is_Finite (B (I)) then
            return (Unstable, 0, 0, I - B'First);
         end if;
      end loop;
      return (Success, 0, 0);
   end Ldlt_Solve;
end Ricemath_Frame.Linalg;
