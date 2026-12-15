package body Ricemath_Frame.Projection
  with SPARK_Mode => Off
is
   --  Float arithmetic retains the Rust operation order.
   function Failure (F : Error) return Results.Result
   is (if F.Kind = Invalid_Input
       then (Invalid_Input, F.Name_Length, F.Reason_Length, F)
       else (No_Value, 0, F.Reason_Length, F));
   function Checked (V : N.Vector_2) return Results.Result
   is (if (for all X of V => E.Helpers.Is_Finite (X))
       then (Success, 0, 0, V)
       else Failure (E.Overflow));
   function Load
     (Qx, Qy : Real; Start, Finish : N.Vector_2; Project : Boolean)
      return Results.Result;
   function Load
     (Qx, Qy : Real; Start, Finish : N.Vector_2; Project : Boolean)
      return Results.Result
   is
      F : constant Error :=
        (if Project then E.Finite ("qy", Qy) else E.Finite ("qx", Qx));
   begin
      if F.Kind /= Success then
         return Failure (F);
      end if;
      if E.Finite ("qy", Qy).Kind /= Success then
         return Failure (E.Finite ("qy", Qy));
      end if;
      declare
         D : constant E.Directions.Result := E.Direction (Start, Finish);
      begin
         if D.Kind /= Success then
            return Failure (D.Fault);
         end if;
         declare
            C : constant Real := D.Value (0);
            S : constant Real := D.Value (1);
            W : constant Real := Qy * abs C;
         begin
            return
              Checked
                (if Project
                 then [S * W, C * W]
                 else [C * Qx + S * Qy, C * Qy - S * Qx]);
         end;
      end;
   end Load;
   function Local_Load
     (Qx, Qy : Real; Start, Finish : N.Vector_2) return Results.Result
   is (Load (Qx, Qy, Start, Finish, False));
   function Projected_Load
     (Qy : Real; Start, Finish : N.Vector_2) return Results.Result
   is (Load (0.0, Qy, Start, Finish, True));
end Ricemath_Frame.Projection;
