with Ada.Strings.Fixed;
with Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Interfaces;       use Interfaces;
with Ricemath_Frame.Band;
with Ricemath_Frame.Inclined;

package body Inclined_Band_Tests is
   use Ricemath_Frame;

   Path : constant String := "ada/tests/inclined_band_vectors.tsv";

   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      with function Bits (X : Real) return Unsigned_64;
      Tag : String;
   package Cases is
      procedure Agreement;
      procedure Errors;
   end Cases;

   package body Cases is
      use N;
      package B is new Ricemath_Frame.Band (Real, N);
      package I is new Ricemath_Frame.Inclined (Real, N);
      C : constant Real := Real (Long_Float'(0.6));
      S : constant Real := Real (Long_Float'(0.8));

      procedure Ok (Fault : Error);
      procedure Ok (Fault : Error) is
      begin
         Assert (Fault.Kind = Success, Tag & " " & Display (Fault));
      end Ok;

      --  Compare the bits of Got with the Rust row Name.
      procedure Same (Name : String; Got : Real_Array);
      procedure Same (Name : String; Got : Real_Array) is
         Source : constant Table := Read (Path);
         Found  : Boolean := False;
      begin
         for Row in 1 .. Row_Count (Source) loop
            if Field (Source, Row, 1) = Tag
              and then Field (Source, Row, 2) = Name
            then
               declare
                  Text  : constant String := Field (Source, Row, 3);
                  First : Positive := Text'First;
               begin
                  Found := True;
                  Assert (Text'Length = 17 * Got'Length - 1, Name & " length");
                  for X of Got loop
                     Assert
                       (Hex_Bits (Text (First .. First + 15)) = Bits (X),
                        Tag & " " & Name);
                     First := First + 17;
                  end loop;
               end;
            end if;
         end loop;
         Assert (Found, "missing row " & Name);
      end Same;

      --  The system of the generator: order 6, half-bandwidth 2.
      function Matrix return Real_Array;
      function Matrix return Real_Array is
      begin
         return A : Real_Array (0 .. 35) := [others => Zero] do
            for K in A'Range loop
               case abs (K / 6 - K mod 6) is
                  when 0      =>
                     A (K) := Real (Long_Float'(7.3));
                     A (K) := A (K) + Real (K / 6) / Real (Long_Float'(3.0));

                  when 1      =>
                     A (K) := Real (Long_Float'(-1.7));

                  when 2      =>
                     A (K) := Real (Long_Float'(0.3));

                  when others =>
                     null;
               end case;
            end loop;
         end return;
      end Matrix;

      function Load return Real_Array;
      function Load return Real_Array is
      begin
         return F : Real_Array (0 .. 5) := [others => Zero] do
            for J in F'Range loop
               F (J) :=
                 Real (J) / Real (Long_Float'(7.0)) + Real (Long_Float'(1.1));
            end loop;
         end return;
      end Load;

      procedure Agreement is
         A     : constant Real_Array := Matrix;
         K     : Real_Array := Matrix;
         F     : Real_Array := Load;
         V     : Real_Array := Load;
         X     : Real_Array := Load;
         M     : Real_Array (0 .. 17) := [others => Real (Long_Float'(9.0))];
         T     : I.Matrix_3;
         Width : Natural;
      begin
         Same ("matrix", A);
         Same ("load", X);
         Ok (I.Inclined_Rotation (C, S, T));
         Same
           ("rotation",
            [T (0) (0),
             T (0) (1),
             T (0) (2),
             T (1) (0),
             T (1) (1),
             T (1) (2),
             T (2) (0),
             T (2) (1),
             T (2) (2)]);
         Ok (I.Inclined_Restrain (K, F, 1, C, S));
         Same ("restrain_k", K);
         Same ("restrain_f", F);
         Ok (I.Inclined_Restore (V, 1, C, S));
         Same ("restore", V);
         Ok (B.Half_Bandwidth (A, 6, Width));
         Assert (Width = 2, "half bandwidth");
         Ok (B.Band_From_Dense (A, 6, Width, M));
         Same ("band", M);
         Ok (B.Band_Ldlt_Solve (M, Width, X));
         Same ("factors", M);
         Same ("solution", X);
      end Agreement;

      procedure Check (Fault : Error; Start : String);
      procedure Check (Fault : Error; Start : String) is
         Text : constant String := Display (Fault);
      begin
         Assert (Ada.Strings.Fixed.Index (Text, Start) = 1, Tag & " " & Text);
      end Check;

      procedure Errors is
         K     : Real_Array (0 .. 8) := [others => One];
         F     : Real_Array (0 .. 2) := [others => Zero];
         Short : Real_Array (0 .. 2) := [others => One];
         Two_B : Real_Array (0 .. 1) := [others => One];
         Weak  : Real_Array (0 .. 3) := [One, Zero, One, One];
         T     : I.Matrix_3;
         Width : Natural;
      begin
         Check (I.Inclined_Rotation (One, One, T), "invalid input cos:");
         Assert (T (0) (0) = Zero and T (2) (2) = Zero, "zero T on error");
         Check
           (I.Inclined_Restrain (K, F, 1, One, Zero), "invalid input node:");
         Check
           (I.Inclined_Restrain (Short, F, 0, One, Zero), "invalid input k:");
         Check (I.Inclined_Restore (F, 1, One, Zero), "invalid input node:");
         Check (B.Half_Bandwidth (Short, 2, Width), "invalid input a:");
         Assert (Width = 0, "zero width on error");
         Check (B.Band_From_Dense (K, 2, 1, Short), "invalid input band:");
         Check
           (B.Band_Ldlt_Solve (Short, Natural'Last, Two_B),
            "invalid input band:");
         Check
           (B.Band_Ldlt_Solve (Weak, 1, Two_B),
            "unstable: the stiffness matrix is singular at dof 1");
      end Errors;
   end Cases;

   function Bits_32 is new Ada.Unchecked_Conversion (Float, Unsigned_32);
   function Bits_64 is new Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function Wide (X : Float) return Unsigned_64
   is (Unsigned_64 (Bits_32 (X)));

   package Single is new Cases (Float, Float32, Wide, "f32");
   package Double is new Cases (Long_Float, Float64, Bits_64, "f64");

   procedure Agreement (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
   begin
      Single.Agreement;
      Double.Agreement;
   end Agreement;

   procedure Errors (Object : in out Fixture_Tests.Test) is
      pragma Unreferenced (Object);
   begin
      Single.Errors;
      Double.Errors;
   end Errors;
end Inclined_Band_Tests;
