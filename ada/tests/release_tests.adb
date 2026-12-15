with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Replay_Rules;
with Ricemath_Frame.Releases;
with Ricemath_Frame.Projection;

package body Release_Tests is
   use Ricemath_Frame;
   package F is new Ricemath_Frame.Releases (Long_Float, Float64);
   package P is new Ricemath_Frame.Projection (Long_Float, Float64);
   use Float64;
   type Lengths is array (Positive range <>) of Long_Float;
   Ls : constant Lengths := [0.75, 3.0, 1.0E13];
   V  : constant Vector_6 := [7.0, -11.0, 13.0, -17.0, 19.0, -23.0];
   procedure Close (A, B, Scale : Long_Float);
   procedure Close (A, B, Scale : Long_Float) is
   begin
      Assert
        (abs (A - B)
         <= 8.0
            * (Long_Float'Adjacent (abs Scale, Long_Float'Last) - abs Scale),
         "property tolerance");
   end Close;
   procedure Matrices (L : Long_Float; Ends : Float64.Release);
   procedure Matrices (L : Long_Float; Ends : Float64.Release) is
      K     : constant F.El.Matrix_6 :=
        F.Released_Local_Stiffness (2.0E8, 0.004, 8.0E-5, L, Ends).Value;
      Raw   : constant F.El.Matrix_6 :=
        F.El.Frame_Local_Stiffness (2.0E8, 0.004, 8.0E-5, L).Value;
      Out_F : constant Vector_6 := F.Released_Fixed_End (L, V, Ends).Value;
   begin
      for R in 0 .. 5 loop
         for C in 0 .. 5 loop
            if Ends = Neither then
               Assert
                 (Replay_Rules.Same_Bits (K (R, C), Raw (R, C)),
                  "unreleased bits");
            end if;
            if ((Ends in Start | Both) and (R = 2 or C = 2))
              or ((Ends in End_Release | Both) and (R = 5 or C = 5))
            then
               Assert
                 (Replay_Rules.Same_Bits (K (R, C), 0.0), "released zero");
            end if;
            Close
              (K (R, C),
               K (C, R),
               Long_Float'Max (abs K (R, C), abs K (C, R)));
         end loop;
      end loop;
      Close
        (Out_F (1) + Out_F (4),
         V (1) + V (4),
         Long_Float'Max (abs Out_F (1), abs Out_F (4)));
      Close
        (Out_F (2) + Out_F (5) + L * Out_F (4),
         V (2) + V (5) + L * V (4),
         Long_Float'Max (23.0, abs (L * V (4))));
      Assert (Out_F (0) = V (0) and Out_F (3) = V (3), "axial unchanged");
      if Ends in Start | Both then
         Assert (Replay_Rules.Same_Bits (Out_F (2), 0.0), "start moment");
      end if;
      if Ends in End_Release | Both then
         Assert (Replay_Rules.Same_Bits (Out_F (5), 0.0), "end moment");
      end if;
   end Matrices;
   procedure Properties (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      Ends_List : constant Node_Array :=
        [[3.0, 4.0], [-3.0, 4.0], [0.0, -5.0], [5.0, 0.0], [1.0E20, 1.0E20]];
      Loads     : constant Node_Array :=
        [[3.0, -7.0], [0.0, 0.0], [-11.0, 2.0]];
   begin
      for L of Ls loop
         for Ends in Float64.Release loop
            Matrices (L, Ends);
         end loop;
      end loop;
      for Finish of Ends_List loop
         for Q of Loads loop
            declare
               W    : constant Vector_2 :=
                 P.Local_Load (Q (0), Q (1), [0.0, 0.0], Finish).Value;
               Norm : constant Long_Float := F.El.Helpers.Hypot (Q (0), Q (1));
            begin
               Close (F.El.Helpers.Hypot (W (0), W (1)), Norm, Norm);
            end;
         end loop;
      end loop;
      for X of Lengths'([-3.0, 3.0]) loop
         for Y of Lengths'([-4.0, 4.0]) loop
            declare
               W : constant Vector_2 :=
                 P.Projected_Load (-10.0, [0.0, 0.0], [X, Y]).Value;
            begin
               Close ((Y / 5.0 * W (0) + X / 5.0 * W (1)) * 5.0, -30.0, 30.0);
               Assert
                 (abs (X / 5.0 * W (0) - Y / 5.0 * W (1)) <= 80.0 * Epsilon,
                  "vertical direction");
            end;
         end loop;
      end loop;
      for Y of Lengths'([-5.0, 5.0]) loop
         for W of P.Projected_Load (-10.0, [0.0, 0.0], [0.0, Y]).Value loop
            Assert (W = 0.0, "vertical member");
         end loop;
      end loop;
   end Properties;
   procedure Limits (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package F is new Ricemath_Frame.Releases (Long_Float, Float64);
      package P is new Ricemath_Frame.Projection (Long_Float, Float64);
      Nan    : constant Long_Float := To_Float ("nan");
      V      : constant Vector_6 := [-0.0, 2.5, -7.0, 3.0, -11.0, 13.0];
      Raw    : constant F.El.Matrix_6 :=
        F.El.Frame_Local_Stiffness (200.0, 2.0, 3.0, 4.0).Value;
      Rigid  : constant F.El.Matrix_6 :=
        F.Timoshenko_Local_Stiffness (200.0, 1.0E30, 2.0, 1.5, 3.0, 4.0).Value;
      Hinge  : constant F.El.Matrix_6 :=
        F.Released_Local_Stiffness (8.0, 2.0, 1.0, 4.0, Both).Value;
      Spring : constant F.El.Matrix_6 :=
        F.Spring_Local_Stiffness (8.0, 2.0, 1.0, 4.0, 0.0, 0.0).Value;
      Load   : constant Vector_6 :=
        F.Spring_Fixed_End (8.0, 1.0, 4.0, 0.0, 0.0, V).Value;
      Target : constant Vector_6 := F.Released_Fixed_End (4.0, V, Both).Value;
   begin
      Assert
        (P.Local_Load (Nan, Nan, [Nan, Nan], [Nan, Nan]).Fault.Name = "qx",
         "load check order");
      Assert
        (P.Local_Load (1.0, Nan, [Nan, Nan], [Nan, Nan]).Fault.Name = "qy",
         "load check order");
      Assert
        (P.Projected_Load (Nan, [Nan, Nan], [Nan, Nan]).Fault.Name = "qy",
         "projected check order");
      Assert
        (F.Released_Fixed_End (0.0, [others => Nan], Both).Fault.Name = "l",
         "length before vector");
      for J in V'Range loop
         declare
            Bad : Vector_6 := V;
         begin
            Bad (J) := Nan;
            Assert
              (F.Released_Fixed_End (1.0, Bad, Both).Fault.Name = "fef",
               "every vector entry");
         end;
         Assert
           (Replay_Rules.Same_Bits
              (F.Released_Fixed_End (4.0, V, Neither).Value (J), V (J)),
            "unreleased signed zero");
         Assert
           (abs (Load (J) - Target (J)) <= 8.0 * Epsilon * 23.0,
            "spring load hinge limit");
         for K in V'Range loop
            Assert
              (abs (Rigid (J, K) - Raw (J, K)) < 1.0E-10, "shear rigid limit");
            Assert
              (abs (Spring (J, K) - Hinge (J, K)) <= 8.0 * Epsilon,
               "spring hinge limit");
         end loop;
      end loop;
      Assert
        (F.Released_Local_Stiffness (1.0E300, 1.0E10, 1.0, 1.0, Neither).Kind
         = No_Value,
         "overflow");
      Assert
        (F.Released_Fixed_End (0.25, [others => Long_Float'Last], Start).Kind
         = No_Value,
         "overflow");
   end Limits;
end Release_Tests;
