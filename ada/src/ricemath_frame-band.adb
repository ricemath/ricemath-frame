with Ricemath_Frame.Float_Helpers;

package body Ricemath_Frame.Band is
   package H is new Ricemath_Frame.Float_Helpers (Real);

   --  True when the first Count * Count values of A are finite.
   function Finite_Matrix (A : N.Real_Array; Count : Natural) return Boolean;

   function Finite_Matrix (A : N.Real_Array; Count : Natural) return Boolean is
   begin
      for I in 0 .. Count * Count - 1 loop
         if not H.Is_Finite (A (A'First + I)) then
            return False;
         end if;
      end loop;
      return True;
   end Finite_Matrix;

   Not_Finite : constant String := "must be finite";
   function Invalid (Name, Reason : String) return Error
   is ((Invalid_Input, Name'Length, Reason'Length, Name, Reason));

   --  True when Length holds fewer than Rows * Width values.
   function Short (Length, Rows, Width : Natural) return Boolean
   is (Rows > 0 and then Width > 0 and then Rows > Length / Width);

   Short_A    : constant String := "must hold at least n * n values";
   Short_Band : constant String := "must hold at least n * (bw + 1) values";

   function Half_Bandwidth
     (A : N.Real_Array; Count : Natural; Bw : out Natural) return Error is
   begin
      Bw := 0;
      if Short (A'Length, Count, Count) then
         return Invalid ("a", Short_A);
      end if;
      if not Finite_Matrix (A, Count) then
         return Invalid ("a", Not_Finite);
      end if;
      for I in 0 .. Integer (Count) - 1 loop
         for J in 0 .. I - 1 loop
            if A (A'First + I * Count + J) /= N.Zero then
               Bw := Natural'Max (Bw, I - J);
            end if;
         end loop;
      end loop;
      return (Success, 0, 0);
   end Half_Bandwidth;

   function Band_From_Dense
     (A : N.Real_Array; Count, Bw : Natural; Band : in out N.Real_Array)
      return Error is
   begin
      if Short (A'Length, Count, Count) then
         return Invalid ("a", Short_A);
      end if;
      if Count > 0
        and then (Bw >= Band'Length or else Short (Band'Length, Count, Bw + 1))
      then
         return Invalid ("band", Short_Band);
      end if;
      if not Finite_Matrix (A, Count) then
         return Invalid ("a", Not_Finite);
      end if;
      for I in 0 .. Integer (Count) - 1 loop
         for D in 0 .. Bw loop
            Band (Band'First + I * (Bw + 1) + D) :=
              (if D <= I then A (A'First + I * Count + I - D) else N.Zero);
         end loop;
      end loop;
      return (Success, 0, 0);
   end Band_From_Dense;

   --  Factor in place; row zero starts at Band'First.
   function Factor
     (Band : in out N.Real_Array; Count, Bw : Natural) return Error;

   function Factor
     (Band : in out N.Real_Array; Count, Bw : Natural) return Error
   is
      W     : constant Positive := Bw + 1;
      F     : constant Natural := Band'First;
      Limit : constant Real := N.Pivot_Ulps * N.Epsilon;
   begin
      for I in 0 .. Integer (Count) - 1 loop
         declare
            First    : constant Natural := Integer'Max (I - Bw, 0);
            Original : constant Real := Band (F + I * W);
            D        : Real := Original;
         begin
            for J in First .. I - 1 loop
               declare
                  S : Real := Band (F + I * W + (I - J));
               begin
                  for K in Integer'Max (J - Bw, First) .. J - 1 loop
                     S :=
                       S
                       - Band (F + I * W + (I - K))
                         * Band (F + J * W + (J - K))
                         * Band (F + K * W);
                  end loop;
                  Band (F + I * W + (I - J)) := S / Band (F + J * W);
               end;
            end loop;
            for K in First .. I - 1 loop
               D :=
                 D
                 - Band (F + I * W + (I - K))
                   * Band (F + I * W + (I - K))
                   * Band (F + K * W);
            end loop;
            --  NaN fails the test too.
            if not (D > Limit * Original) then
               return (Unstable, 0, 0, I);
            end if;
            Band (F + I * W) := D;
         end;
      end loop;
      return (Success, 0, 0);
   end Factor;

   function Band_Ldlt_Solve
     (Band : in out N.Real_Array; Bw : Natural; B : in out N.Real_Array)
      return Error
   is
      Count : constant Natural := B'Length;
      F     : constant Natural := Band'First;
      S     : Real;
   begin
      if Count = 0 then
         return (Success, 0, 0);
      end if;
      if Bw >= Band'Length or else Short (Band'Length, Count, Bw + 1) then
         return Invalid ("band", Short_Band);
      end if;
      for I in B'Range loop
         if not H.Is_Finite (B (I)) then
            return Invalid ("b", Not_Finite);
         end if;
      end loop;
      declare
         W     : constant Positive := Bw + 1;
         Fault : constant Error := Factor (Band, Count, Bw);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
         for I in 0 .. Count - 1 loop
            S := B (B'First + I);
            for K in Integer'Max (I - Bw, 0) .. I - 1 loop
               S := S - Band (F + I * W + (I - K)) * B (B'First + K);
            end loop;
            B (B'First + I) := S;
         end loop;
         for I in reverse 0 .. Count - 1 loop
            S := B (B'First + I) / Band (F + I * W);
            for K in I + 1 .. Integer'Min (I + W, Count) - 1 loop
               S := S - Band (F + K * W + (K - I)) * B (B'First + K);
            end loop;
            B (B'First + I) := S;
         end loop;
      end;
      for I in B'Range loop
         if not H.Is_Finite (B (I)) then
            return (Unstable, 0, 0, I - B'First);
         end if;
      end loop;
      return (Success, 0, 0);
   end Band_Ldlt_Solve;
end Ricemath_Frame.Band;
