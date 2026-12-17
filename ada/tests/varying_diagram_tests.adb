with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Replay_Rules;
with Ricemath_Frame.Varying;
with Ricemath_Frame.Diagram;
with Ricemath_Frame.Float_Helpers;

package body Varying_Diagram_Tests is
   use Ricemath_Frame;
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
   package Cases is
      procedure Run;
   end Cases;
   package body Cases is
      use N;
      package V is new Varying (Real, N);
      package D is new Diagram (Real, N);
      package H is new Float_Helpers (Real);
      Nan : constant Real := H.From_F64 (Fixture_Reader.To_Float ("nan"));
      Z   : constant Vector_6 := [others => 0.0];
      procedure Close (Got, Want, Scale : Real; Ulps : Real := 16.0);
      procedure Close (Got, Want, Scale : Real; Ulps : Real := 16.0) is
      begin
         Assert
           (abs (Got - Want) <= Ulps * Epsilon * abs Scale, "mechanics bound");
      end Close;
      procedure Named (F : Error; Name, Reason : String);
      procedure Named (F : Error; Name, Reason : String) is
      begin
         Assert
           (F.Kind = Invalid_Input
            and then F.Name = Name
            and then F.Reason = Reason,
            "error order and text: " & Name);
      end Named;
      procedure Linear_Balance;
      procedure Linear_Balance is
         type Loads is array (Positive range <>) of Real_Array (0 .. 4);
         Inputs : constant Loads :=
           [[12.0, 12.0, 0.0, 6.0, 6.0],
            [0.0, 9.0, 0.0, 4.0, 4.0],
            [9.0, 0.0, 0.0, 4.0, 4.0],
            [-5.0, -10.0, 1.0, 4.0, 5.0],
            [3.0, 7.0, 1.0, 1.0 + 2.0**(-18), 2.0],
            [4.0, -2.0, 0.5, 2.5, 3.0],
            [1.0, 1.0, 3.0, 4.0, 4.0],
            [-8.0, 2.0, 0.0, 1.0, 8.0]];
      begin
         for C of Inputs loop
            declare
               F      : constant Vector_6 :=
                 V.Fef_Linear (C (0), C (1), C (2), C (3), C (4)).Value;
               Span   : constant Real := C (3) - C (2);
               Total  : constant Real := -(C (0) + C (1)) * Span / 2.0;
               Moment : constant Real :=
                 Span
                 * (C (2)
                    * (C (0) + C (1))
                    / 2.0
                    + Span * (C (0) + 2.0 * C (1)) / 6.0);
               Lever  : constant Real := C (4) * F (4);
            begin
               Close
                 (F (1) + F (4),
                  Total,
                  Real'Max (abs Total, Real'Max (abs F (1), abs F (4))));
               Close
                 (F (2) + F (5) + Lever,
                  -Moment,
                  Real'Max (abs Moment, abs Lever));
               Assert (F (0) = 0.0 and F (3) = 0.0, "transverse only");
            end;
         end loop;
      end Linear_Balance;
      procedure Superposition;
      procedure Superposition is
         type Pairs is array (Positive range <>) of Vector_2;
         Inputs : constant Pairs :=
           [[6.0, 4.0], [-3.5, 8.0], [1.0, 1.0], [2.0**(-18), 2.0]];
      begin
         for C of Inputs loop
            declare
               Rise : constant Vector_6 :=
                 V.Fef_Linear (0.0, C (0), 0.0, C (1), C (1)).Value;
               Fall : constant Vector_6 :=
                 V.Fef_Linear (C (0), 0.0, 0.0, C (1), C (1)).Value;
               Both : constant Vector_6 :=
                 V.Fef_Linear (C (0), C (0), 0.0, C (1), C (1)).Value;
            begin
               for J in Both'Range loop
                  Close (Rise (J) + Fall (J), Both (J), abs Both (J), 8.0);
               end loop;
            end;
         end loop;
      end Superposition;
      procedure Axial_Balance;
      procedure Axial_Balance is
         type Triples is array (Positive range <>) of Vector_3;
         Uniform : constant Triples :=
           [[5.0, 4.0, 0.0],
            [-2.5, 10.0, 0.0],
            [1.0E-6, 3.0, 0.0],
            [-7.0, 0.2, 0.0]];
         Point   : constant Triples :=
           [[12.0, 0.0, 6.0],
            [12.0, 2.5, 6.0],
            [12.0, 6.0, 6.0],
            [-7.0, 0.1, 0.2],
            [3.0, 1.0, 4.0]];
         procedure Zeros (F : Vector_6);
         procedure Zeros (F : Vector_6) is
         begin
            for J in F'Range loop
               if J /= 0 and J /= 3 then
                  Assert
                    (Replay_Rules.Same_Bits (Long_Float (F (J)), 0.0),
                     "axial load has exact zero transverse entries");
               end if;
            end loop;
         end Zeros;
      begin
         for C of Uniform loop
            declare
               F : constant Vector_6 :=
                 V.Fef_Axial_Uniform (C (0), C (1)).Value;
            begin
               Close (F (0) + F (3), -(C (0) * C (1)), C (0) * C (1));
               Zeros (F);
            end;
         end loop;
         for C of Point loop
            declare
               F : constant Vector_6 :=
                 V.Fef_Axial_Point (C (0), C (1), C (2)).Value;
            begin
               Close (F (0) + F (3), -C (0), C (0));
               Zeros (F);
            end;
         end loop;
         Assert
           (V.Fef_Axial_Point (12.5, 0.0, 4.0).Value (0) = -12.5,
            "point at start is exact");
      end Axial_Balance;
      procedure Uniform_Diagram;
      procedure Uniform_Diagram is
         Q     : constant Vector_6 := [3.0, -7.0, 11.0, 13.0, 17.0, 19.0];
         Other : Vector_6 := Q;
         Start : constant Vector_3 :=
           D.Section_Forces (Q, -2.0, 4.0, 6.0, 0.0).Value;
         Disp  : constant Vector_6 := [0.7, -1.3, 0.2, -0.9, 2.1, -0.4];
         Ends  : constant Vector_2 := [0.0, 5.3];
      begin
         Assert (Start = [-3.0, -7.0, -11.0], "start forces");
         Other (3 .. 5) := [others => -99.0];
         Assert
           (D.Section_Forces (Q, -2.0, 4.0, 6.0, 2.5).Value
            = D.Section_Forces (Other, -2.0, 4.0, 6.0, 2.5).Value,
            "unused end forces");
         for J in Ends'Range loop
            declare
               Got : constant Vector_2 :=
                 D.Section_Deflection (Disp, 17.0, 0.3, -2.7, 5.3, Ends (J))
                   .Value;
            begin
               Close (Got (0), Disp (3 * J), Disp (3 * J), 4.0);
               Close (Got (1), Disp (3 * J + 1), Disp (3 * J + 1), 4.0);
            end;
         end loop;
         Close
           (D.Section_Deflection (Z, 17.0, 0.3, -2.7, 5.3, 2.65).Value (1),
            -2.7 * 5.3**4 / (384.0 * 17.0 * 0.3),
            1.0,
            8.0);
         Close
           (D.Section_Forces
              ([0.0, 3.7 * 5.3 / 2.0, 0.0, 0.0, 0.0, 0.0],
               -3.7,
               0.0,
               5.3,
               2.65)
              .Value (2),
            3.7 * 5.3 * 5.3 / 8.0,
            16.0,
            8.0);
      end Uniform_Diagram;
      procedure Loaded_Diagram;
      procedure Loaded_Diagram is
         Q        : constant Vector_6 := [2.0, 4.0, 3.0, 1.0, -2.0, 0.5];
         Stations : constant Real_Array := [0.0, 0.4, 1.0, 2.0, 3.6, 4.0];
         Disp     : constant Vector_6 := [1.0, 0.2, -0.1, 2.0, -0.3, 0.15];
         Hstep    : constant Real := 2.0**(-10);
      begin
         for X of Stations loop
            declare
               F      : constant Vector_3 :=
                 D.Section_Forces (Q, -3.0, 0.0, 4.0, X).Value;
               G      : constant Vector_3 :=
                 D.Section_Forces_Linear (Q, -3.0, -3.0, 0.0, 4.0, 4.0, X)
                   .Value;
               Base   : constant Vector_2 :=
                 D.Section_Deflection (Disp, 8.0, 2.0, 3.0, 4.0, X).Value;
               Linear : constant Vector_2 :=
                 D.Section_Deflection_Linear
                   (Disp, 8.0, 2.0, (3.0, 3.0, 0.0, 4.0), 4.0, X)
                   .Value;
            begin
               for J in F'Range loop
                  Close (G (J), F (J), 32.0);
               end loop;
               Close (Linear (1), Base (1), 4.0, 32.0);
               Assert
                 (D.Section_Forces_Point (Q, 0.0, 2.0, 4.0, X).Value
                  = D.Section_Forces (Q, 0.0, 0.0, 4.0, X).Value,
                  "zero point load");
            end;
         end loop;
         Assert
           (D.Section_Forces_Point (Q, 3.0, 2.0, 4.0, 2.0).Value (1) = Q (1),
            "point station is left");
         Assert
           (D.Section_Forces_Point (Q, 3.0, 2.0, 4.0, 2.0 + Hstep).Value (1)
            = Q (1) + 3.0,
            "point shear jumps");
         Assert
           (D.Section_Forces_Couple (Q, 3.0, 2.0, 4.0, 2.0).Value (2) = 5.0,
            "couple station is left");
         Close
           (D.Section_Forces_Couple (Q, 3.0, 2.0, 4.0, 2.0 + Hstep).Value (2),
            2.0 + 4.0 * Hstep,
            8.0);
         Close
           (D.Section_Deflection_Point (Z, 8.0, 2.0, 3.0, 2.0, 4.0, 2.0).Value
              (1),
            3.0 * 64.0 / (192.0 * 16.0),
            1.0);
      end Loaded_Diagram;
      procedure Varying_Errors;
      procedure Varying_Errors is
         Finite   : constant String := "must be finite";
         Positive : constant String := "must be finite and greater than 0";
         Bound    : constant String := "must be finite, with a < b <= l";
         Point    : constant String := "must be finite, with 0 <= a <= l";
      begin
         Named (V.Fef_Linear (Nan, Nan, -1.0, 0.0, 0.0).Fault, "w1", Finite);
         Named (V.Fef_Linear (1.0, Nan, -1.0, 0.0, 0.0).Fault, "w2", Finite);
         Named (V.Fef_Linear (1.0, 2.0, -1.0, 0.0, 0.0).Fault, "l", Positive);
         Named
           (V.Fef_Linear (1.0, 2.0, -0.1, 1.0, 4.0).Fault,
            "a",
            "must be finite and at least 0");
         Named (V.Fef_Linear (1.0, 1.0, 0.0, 0.0, 4.0).Fault, "b", Bound);
         Named (V.Fef_Linear (1.0, 2.0, 2.0, 1.0, 4.0).Fault, "b", Bound);
         Named (V.Fef_Linear (1.0, 2.0, 0.0, 5.0, 4.0).Fault, "b", Bound);
         Named
           (V.Fef_Linear (1.0, 2.0, Nan, Nan, 4.0).Fault,
            "a",
            "must be finite and at least 0");
         Named (V.Fef_Linear (1.0, 2.0, 0.0, Nan, 4.0).Fault, "b", Bound);
         Named (V.Fef_Axial_Uniform (Nan, 0.0).Fault, "n", Finite);
         Named (V.Fef_Axial_Uniform (1.0, 0.0).Fault, "l", Positive);
         Named (V.Fef_Axial_Point (Nan, -1.0, 0.0).Fault, "p", Finite);
         Named (V.Fef_Axial_Point (1.0, -1.0, 0.0).Fault, "l", Positive);
         Named (V.Fef_Axial_Point (1.0, -0.5, 4.0).Fault, "a", Point);
         Named (V.Fef_Axial_Point (1.0, 3.0, 2.0).Fault, "a", Point);
         Named (V.Fef_Axial_Point (1.0, Nan, 4.0).Fault, "a", Point);
         Assert
           (V.Fef_Axial_Uniform (Real'Last, Real'Last).Kind = No_Value,
            "uniform axial overflow");
         Assert
           (V.Fef_Linear (Real'Last, Real'Last, 0.0, 1.0, 4.0).Kind = No_Value,
            "linear overflow");
      end Varying_Errors;
      procedure Diagram_Errors;
      procedure Diagram_Errors is
         Finite   : constant String := "must be finite";
         Positive : constant String := "must be finite and greater than 0";
         Station  : constant String := "must be finite and between 0 and l";
         Bad      : Vector_6 := Z;
         Xs       : constant Real_Array := [-0.1, 2.0, Nan];
      begin
         Bad (5) := Nan;
         Named
           (D.Section_Forces (Bad, Nan, Nan, 0.0, -1.0).Fault, "q", Finite);
         Named (D.Section_Forces (Z, Nan, Nan, 0.0, -1.0).Fault, "w", Finite);
         Named (D.Section_Forces (Z, 0.0, Nan, 0.0, -1.0).Fault, "n", Finite);
         Named
           (D.Section_Forces (Z, 0.0, 0.0, 0.0, -1.0).Fault, "l", Positive);
         Named
           (D.Section_Deflection (Bad, 0.0, 0.0, Nan, 0.0, -1.0).Fault,
            "d",
            Finite);
         Named
           (D.Section_Deflection (Z, 0.0, 0.0, Nan, 0.0, -1.0).Fault,
            "e",
            Positive);
         Named
           (D.Section_Deflection (Z, 1.0, 0.0, Nan, 0.0, -1.0).Fault,
            "i",
            Positive);
         Named
           (D.Section_Deflection (Z, 1.0, 1.0, Nan, 0.0, -1.0).Fault,
            "w",
            Finite);
         Named
           (D.Section_Deflection (Z, 1.0, 1.0, 0.0, 0.0, -1.0).Fault,
            "l",
            Positive);
         for X of Xs loop
            Named (D.Section_Forces (Z, 0.0, 0.0, 1.0, X).Fault, "x", Station);
            Named
              (D.Section_Deflection (Z, 1.0, 1.0, 0.0, 1.0, X).Fault,
               "x",
               Station);
         end loop;
         Named
           (D.Section_Deflection_Point (Bad, 0.0, 0.0, Nan, Nan, 0.0, Nan)
              .Fault,
            "d",
            Finite);
         Named
           (D.Section_Deflection_Couple (Z, 0.0, 0.0, Nan, Nan, 0.0, Nan)
              .Fault,
            "e",
            Positive);
         Named
           (D.Section_Deflection_Linear
              (Z, 1.0, 0.0, (Nan, Nan, Nan, Nan), 0.0, Nan)
              .Fault,
            "i",
            Positive);
         Assert
           (D.Section_Forces (Z, Real'Last, 0.0, 4.0, 2.0).Kind = No_Value,
            "section force overflow");
         Assert
           (D.Section_Deflection (Z, Min_Positive, 0.1, Real'Last, 4.0, 2.0)
              .Kind
            = No_Value,
            "deflection overflow");
      end Diagram_Errors;
      procedure Endpoints_And_Derivatives;
      procedure Endpoints_And_Derivatives is
         Q         : constant Vector_6 := [2.0, 19.0, -3.0, 0.0, 0.0, 0.0];
         Disp      : constant Vector_6 := [0.0, -0.0, 0.0, 1.0, 0.2, -0.1];
         Stations  : constant Real_Array := [0.5, 1.0, 3.0];
         Ends      : constant Vector_2 := [0.0, 4.0];
         Locations : constant Real_Array := [0.0, 1.0, 2.0, 4.0];
         Step      : constant Real := 2.0**(-5);
      begin
         for X of Ends loop
            declare
               Base   : constant Vector_2 :=
                 D.Section_Deflection (Disp, 8.0, 2.0, 0.0, 4.0, X).Value;
               Linear : constant Vector_2 :=
                 D.Section_Deflection_Linear
                   (Disp, 8.0, 2.0, (-2.0, 5.0, 0.5, 3.0), 4.0, X)
                   .Value;
            begin
               for A of Locations loop
                  declare
                     P : constant Vector_2 :=
                       D.Section_Deflection_Point
                         (Disp, 8.0, 2.0, 3.0, A, 4.0, X)
                         .Value;
                     C : constant Vector_2 :=
                       D.Section_Deflection_Couple
                         (Disp, 8.0, 2.0, 3.0, A, 4.0, X)
                         .Value;
                  begin
                     for J in Base'Range loop
                        Assert
                          (Replay_Rules.Same_Bits
                             (Long_Float (P (J)), Long_Float (Base (J)))
                           and Replay_Rules.Same_Bits
                                 (Long_Float (C (J)), Long_Float (Base (J)))
                           and Replay_Rules.Same_Bits
                                 (Long_Float (Linear (J)),
                                  Long_Float (Base (J))),
                           "loaded endpoints keep base bits");
                     end loop;
                  end;
               end loop;
            end;
         end loop;
         for X of Stations loop
            declare
               Left  : constant Vector_3 :=
                 D.Section_Forces (Q, -2.7, 1.5, 4.0, X).Value;
               Right : constant Vector_3 :=
                 D.Section_Forces (Q, -2.7, 1.5, 4.0, X + Step).Value;
               Mid   : constant Vector_3 :=
                 D.Section_Forces (Q, -2.7, 1.5, 4.0, X + Step / 2.0).Value;
            begin
               Close ((Right (2) - Left (2)) / Step, Mid (1), 256.0);
            end;
         end loop;
      end Endpoints_And_Derivatives;
      procedure Run is
      begin
         Linear_Balance;
         Superposition;
         Axial_Balance;
         Uniform_Diagram;
         Loaded_Diagram;
         Varying_Errors;
         Diagram_Errors;
         Endpoints_And_Derivatives;
      end Run;
   end Cases;
   procedure Properties (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
      package Single is new Cases (Float, Float32);
      package Double is new Cases (Long_Float, Float64);
   begin
      Single.Run;
      Double.Run;
   end Properties;
end Varying_Diagram_Tests;
