with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Frame.Thermal;
with Ricemath_Frame.Trusses;
with Ricemath_Frame.Element;

package body Thermal_Truss_Tests is
   use Ricemath_Frame;
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
   package Cases is
      procedure Run;
   end Cases;
   package body Cases is
      use N;
      package Th is new Thermal (Real, N);
      package Tr is new Trusses (Real, N);
      package El is new Element (Real, N);
      procedure Named (E : Error; Name : String);
      procedure Named (E : Error; Name : String) is
      begin
         Assert (E.Kind = Invalid_Input and then E.Name = Name, Name);
      end Named;
      procedure Thermal_Properties;
      procedure Thermal_Properties is
      begin
         for Dt in -1 .. 1 loop
            for Grad in -1 .. 1 loop
               declare
                  X    : constant N.Vector_6 :=
                    Th.Fef_Thermal
                      (128.0, 0.5, 0.25, 0.125, Real (Dt), 0.0, 2.0)
                      .Value;
                  Y    : constant N.Vector_6 :=
                    Th.Fef_Thermal
                      (128.0, 0.5, 0.25, 0.125, 0.0, Real (Grad), 2.0)
                      .Value;
                  Z    : constant N.Vector_6 :=
                    Th.Fef_Thermal
                      (128.0, 0.5, 0.25, 0.125, Real (Dt), Real (Grad), 2.0)
                      .Value;
                  Free : constant N.Vector_6 :=
                    [0.0,
                     0.0,
                     0.0,
                     Real (Dt) / 2.0,
                     -Real (Grad) / 2.0,
                     -Real (Grad) / 4.0];
                  K    : constant El.Matrix_6 :=
                    El.Frame_Local_Stiffness (128.0, 0.5, 0.25, 4.0).Value;
               begin
                  Assert
                    (X (0) = -X (3) and Y (2) = -Y (5), "thermal balance");
                  for R in 0 .. 5 loop
                     declare
                        Sum : Real := 0.0;
                     begin
                        for C in 0 .. 5 loop
                           Sum := Sum - K (R, C) * Free (C);
                        end loop;
                        Assert (Z (R) = X (R) + Y (R), "superposition");
                        Assert (Z (R) = Sum, "restrained free expansion");
                     end;
                  end loop;
               end;
            end loop;
         end loop;
      end Thermal_Properties;
      procedure Errors;
      procedure Errors is
         A   : Real_Array (0 .. 6) := [others => 1.0];
         Nan : constant Real :=
           El.Helpers.From_F64 (Fixture_Reader.To_Float ("nan"));
         function Name (J : Natural) return String
         is (case J is
               when 0      => "e",
               when 1      => "a",
               when 2      => "i",
               when 3      => "alpha",
               when 4      => "dt",
               when 5      => "dt_grad",
               when others => "depth");
      begin
         for J in A'Range loop
            A (J .. A'Last) := [others => Nan];
            Named
              (Th.Fef_Thermal (A (0), A (1), A (2), A (3), A (4), A (5), A (6))
                 .Fault,
               Name (J));
            A (J) := 1.0;
         end loop;
         Named
           (Th.Fef_Thermal (1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0).Fault, "depth");
         Assert
           (Th.Fef_Thermal (Real'Last, 2.0, 1.0, 1.0, 1.0, 0.0, 1.0).Kind
            = No_Value,
            "thermal overflow");
      end Errors;
      procedure Recovery;
      procedure Recovery is
         Ns      : aliased Node_Array := [[0.0, 0.0], [4.0, 0.0]];
         Bs      : aliased Bar_Array := [(0, 1, 8.0, 2.0)];
         Ss      : aliased Support_Array := [1 .. 0 => <>];
         Ls      : aliased Nodal_Load_Array := [1 .. 0 => <>];
         Item    : constant Truss :=
           (Ns'Unchecked_Access,
            Bs'Unchecked_Access,
            Ss'Unchecked_Access,
            Ls'Unchecked_Access);
         U       : Real_Array := [0.0, 0.0, 0.5, 0.0];
         Q       : Real_Array (3 .. 3) := [others => 0.0];
         Empty   : Real_Array (1 .. 0) := [others => 0.0];
         Empty_U : constant Real_Array (1 .. 0) := [others => 0.0];
         Nan     : constant Real :=
           El.Helpers.From_F64 (Fixture_Reader.To_Float ("nan"));
      begin
         Assert
           (Tr.Bar_Forces (Item, U, Q).Kind = Success and Q (3) = 2.0,
            "axial extension, arbitrary array bounds");
         Assert
           (Tr.Bar_Forces_Imposed (Item, [0.125], U, Q).Kind = Success
            and Q (3) = 0.0,
            "free initial strain");
         Assert
           (Tr.Bar_Forces_Imposed (Item, [0.0], U, Q).Kind = Success
            and Q (3) = 2.0,
            "zero strain preserves force");
         Named (Tr.Bar_Forces (Item, Empty_U, Empty), "disp");
         Named (Tr.Bar_Forces (Item, U, Empty), "out");
         Named
           (Tr.Bar_Forces_Imposed (Item, Empty_U, Empty_U, Empty), "strain");
         Named (Tr.Bar_Forces_Imposed (Item, [Nan], Empty_U, Empty), "strain");
         Ns (1) := [3.0, 4.0];
         U := [0.0, 0.0, 3.0, 4.0];
         Assert
           (Tr.Bar_Forces (Item, U, Q).Kind = Success
            and abs (Q (3) - 16.0) <= 16.0 * Epsilon,
            "inclined tension");
         U := [3.0, 4.0, 0.0, 0.0];
         Assert
           (Tr.Bar_Forces (Item, U, Q).Kind = Success
            and abs (Q (3) + 16.0) <= 16.0 * Epsilon,
            "inclined compression");
         U := [2.0, 3.0, 2.0, 3.0];
         Assert
           (Tr.Bar_Forces (Item, U, Q).Kind = Success and Q (3) = 0.0,
            "rigid translation");
         Assert
           (Tr.Bar_Forces_Imposed (Item, [Real'Last], U, Q).Kind = No_Value
            and Q (3) = 0.0,
            "strain overflow leaves base output");
         U (2) := Nan;
         Assert
           (Tr.Bar_Forces (Item, U, Q).Kind = No_Value, "nonfinite force");
         Ns (0) (0) := Nan;
         Named
           (Tr.Bar_Forces_Imposed (Item, Empty_U, Empty_U, Empty), "nodes");
      end Recovery;
      procedure Run is
      begin
         Thermal_Properties;
         Errors;
         Recovery;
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
end Thermal_Truss_Tests;
