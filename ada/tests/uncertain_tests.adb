--  Numbers with an uncertainty. Run from the repository root:
--  uncertain_tests tests/data/uncertain_reference.tsv
--  Link with the C library (libricemath_frame_capi).
with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Frame;
with Ricemath_Frame.Element;
with Ricemath_Frame.Fixed_End;
with Ricemath_Frame.Frame3d;
with Ricemath_Frame.Inclined;
with Ricemath_Frame.Releases;
with Ricemath_Frame.Thermal;
with Ricemath_Frame.Uncertain;

procedure Uncertain_Tests is
   use Ricemath_Frame.Uncertain;
   use type Ricemath_Frame.Status_Kind;
   package N renames Ricemath_Frame.Float64;
   package P is new Ricemath_Frame.Fixed_End (Long_Float, N);
   package El is new Ricemath_Frame.Element (Long_Float, N);
   package Th is new Ricemath_Frame.Thermal (Long_Float, N);
   package Inc is new Ricemath_Frame.Inclined (Long_Float, N);
   package Rel is new Ricemath_Frame.Releases (Long_Float, N);
   package F3 is new Ricemath_Frame.Frame3d (Long_Float, N);

   procedure Fail (Text : String);
   procedure Fail (Text : String) is
   begin
      Ada.Text_IO.Put_Line ("FAIL: " & Text);
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
      raise Program_Error with Text;
   end Fail;


   function Run
     (Name : String; X : Measured_Array) return Result;
   function Run
     (Name : String; X : Measured_Array) return Result is
      F : constant Positive := X'First;
   begin
      if Name = "fef_uniform" then
         return Fef_Uniform (X (F), X (F + 1));
      elsif Name = "fef_partial_uniform" then
         return Fef_Partial_Uniform (X (F), X (F + 1), X (F + 2), X (F + 3));
      elsif Name = "fef_point" then
         return Fef_Point (X (F), X (F + 1), X (F + 2));
      elsif Name = "fef_couple" then
         return Fef_Couple (X (F), X (F + 1), X (F + 2));
      elsif Name = "fef_linear" then
         return Fef_Linear
           (X (F), X (F + 1), X (F + 2), X (F + 3), X (F + 4));
      elsif Name = "fef_axial_uniform" then
         return Fef_Axial_Uniform (X (F), X (F + 1));
      elsif Name = "fef_axial_point" then
         return Fef_Axial_Point (X (F), X (F + 1), X (F + 2));
      elsif Name = "frame_local_stiffness" then
         return Frame_Local_Stiffness
           (X (F), X (F + 1), X (F + 2), X (F + 3));
      end if;
      Fail ("unknown function " & Name);
      raise Program_Error;
   end Run;

   procedure Reference (Path : String);
   procedure Reference (Path : String) is
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Tabs  : array (0 .. 5) of Natural := [0 => 0, others => 0];
            Count : Natural := 0;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for K in Line'Range loop
                  if Line (K) = ASCII.HT then
                     Count := Count + 1;
                     Tabs (Count) := K;
                  end if;
               end loop;
               Tabs (Count + 1) := Line'Last + 1;
               if Count /= 4 then
                  Fail ("bad row");
               end if;
               declare
                  Name : constant String :=
                    Line (Line'First .. Tabs (1) - 1);
                  List : constant String := Line (Tabs (1) + 1 .. Tabs (2) - 1);
                  O    : constant Positive :=
                    Positive'Value (Line (Tabs (2) + 1 .. Tabs (3) - 1)) + 1;
                  I    : constant Positive :=
                    Positive'Value (Line (Tabs (3) + 1 .. Tabs (4) - 1)) + 1;
                  Want : constant Long_Float :=
                    Long_Float'Value (Line (Tabs (4) + 1 .. Tabs (5) - 1));
                  X    : Measured_Array (1 .. 7);
                  Used : Natural := 0;
                  From : Positive := List'First;
               begin
                  for K in List'First .. List'Last + 1 loop
                     if K = List'Last + 1 or else List (K) = ',' then
                        Used := Used + 1;
                        X (Used) :=
                          (Value   => Long_Float'Value (List (From .. K - 1)),
                           Std_Dev => 0.0);
                        From := K + 1;
                     end if;
                  end loop;
                  declare
                     R   : constant Result := Run (Name, X (1 .. Used));
                     Got : constant Long_Float := R.Gradient (O, I);
                  begin
                     if (if Want = 0.0 then abs Got > 1.0E-12
                         else abs ((Got - Want) / Want) > 1.0E-9)
                     then
                        Fail ("derivative of " & Name);
                     end if;
                     if R.Items (O).Std_Dev /= 0.0 then
                        Fail ("exact inputs give std_dev 0");
                     end if;
                  end;
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Rows < 500 then
         Fail ("too few rows");
      end if;
   end Reference;

   procedure Plain_Bits;
   procedure Plain_Bits is
      --  A call with plain literals compiles without a qualified expression.
      Plain : constant P.Results.Result := P.Fef_Uniform (-10.0, 4.0);
      U     : constant Result :=
        Fef_Uniform ((-10.0, 0.5), (4.0, 0.01));
   begin
      if Plain.Kind /= Ricemath_Frame.Success then
         Fail ("plain call");
      end if;
      for K in 1 .. 6 loop
         if U.Items (K).Value /= Plain.Value (Plain.Value'First + K - 1) then
            Fail ("the value differs from the plain result");
         end if;
      end loop;
   end Plain_Bits;

   procedure Notes_And_Errors;
   procedure Notes_And_Errors is
      U : constant Result := Fef_Uniform ((-10.0, 0.0), (4.0, 3.0));
      Seen : Boolean := False;
   begin
      for Item of U.Items loop
         if Kind (Item) = Near_Limit then
            Seen := True;
            if Input_Position (Item) /= 2 or else Image (Item) = "" then
               Fail ("the note names the input l");
            end if;
         end if;
      end loop;
      if not Seen then
         Fail ("near_limit gives a note");
      end if;
      begin
         declare
            Bad : constant Result := Fef_Uniform ((-10.0, -1.0), (4.0, 0.0));
         begin
            Fail ("negative std_dev gives" & Natural'Image (Bad.Outputs));
         end;
      exception
         when Uncertain_Error => null;
      end;
   end Notes_And_Errors;
   procedure Same (Got : Result; K : Positive; Want : Long_Float);
   procedure Same (Got : Result; K : Positive; Want : Long_Float) is
   begin
      if Got.Items (K).Value /= Want then
         Fail ("value" & Positive'Image (K) & " differs from the plain call");
      end if;
   end Same;

   --  The std_dev of each output is sqrt (g C g') with the full gradient.
   procedure Variance
     (R : Result; Sd : Measured_Array; Corr : Correlation);
   procedure Variance
     (R : Result; Sd : Measured_Array; Corr : Correlation) is
      F : constant Positive := Sd'First;
   begin
      for O in 1 .. R.Outputs loop
         declare
            V : Long_Float := 0.0;
         begin
            for A in 1 .. R.Inputs loop
               for B in 1 .. R.Inputs loop
                  V := V + R.Gradient (O, A) * R.Gradient (O, B)
                    * Sd (F + A - 1).Std_Dev * Sd (F + B - 1).Std_Dev
                    * (if A = B then 1.0
                       elsif Corr.Size = 0 then 0.0
                       else Corr.Data (A, B));
               end loop;
            end loop;
            if abs (R.Items (O).Std_Dev ** 2 - V)
              > 1.0E-9 * abs V + 1.0E-300
            then
               Fail ("variance of output" & Positive'Image (O));
            end if;
         end;
      end loop;
   end Variance;

   procedure New_Forms;
   procedure New_Forms is
      C2  : constant Correlation :=
        (Size => 2, Data => [[1.0, 0.5], [0.5, 1.0]]);
      C6  : constant Correlation :=
        (Size => 6,
         Data => [for I in 1 .. 6 => [for J in 1 .. 6 =>
                    (if I = J then 1.0 elsif I + J = 5 then 0.3 else 0.0)]]);
      C7  : constant Correlation :=
        (Size => 7,
         Data => [for I in 1 .. 7 => [for J in 1 .. 7 =>
                    (if I = J then 1.0 elsif I + J = 8 then 0.2 else 0.0)]]);
      C3  : constant Correlation :=
        (Size => 3,
         Data => [[1.0, 0.0, 0.4], [0.0, 1.0, 0.0], [0.4, 0.0, 1.0]]);
   begin
      declare
         X : constant Measured_Array :=
           [(2.0E8, 1.0E6), (1.0E-2, 1.0E-4), (8.0E-5, 1.0E-6),
            (1.2E-5, 1.0E-7), (30.0, 2.0), (10.0, 1.0), (0.4, 0.01)];
         Plain : constant Th.Results.Result :=
           Th.Fef_Thermal (2.0E8, 1.0E-2, 8.0E-5, 1.2E-5, 30.0, 10.0, 0.4);
         R : constant Result := Fef_Thermal
           (X (1), X (2), X (3), X (4), X (5), X (6), X (7), C7);
      begin
         for K in 0 .. 5 loop
            Same (R, K + 1, Plain.Value (K));
         end loop;
         Variance (R, X, C7);
      end;
      declare
         X : constant Measured_Array :=
           [(2.0E8, 1.0E6), (8.0E7, 1.0E6), (1.0E-2, 1.0E-4),
            (8.0E-5, 1.0E-6), (9.0E-5, 1.0E-6), (1.0E-5, 1.0E-7),
            (4.0, 0.01)];
         Plain : constant F3.Matrix_Results.Result :=
           F3.Local_Stiffness
             (2.0E8, 8.0E7, 1.0E-2, 8.0E-5, 9.0E-5, 1.0E-5, 4.0);
         R : constant Result := Frame3d_Local_Stiffness
           (X (1), X (2), X (3), X (4), X (5), X (6), X (7), C7);
      begin
         for I in 0 .. 11 loop
            for J in 0 .. 11 loop
               Same (R, 12 * I + J + 1, Plain.Value (I) (J));
            end loop;
         end loop;
         Variance (R, X, C7);
      end;
      declare
         X : constant Measured_Array :=
           [(5.0, 0.1), (100.0, 2.0), (1000.0, 30.0)];
         Plain : constant F3.Real_Results.Result :=
           F3.Amplify_P_Delta_Af (5.0, 100.0, 1000.0);
         R : constant Result :=
           Frame3d_Amplify_P_Delta_Af (X (1), X (2), X (3), C3);
      begin
         Same (R, 1, Plain.Value);
         Variance (R, X, C3);
         --  A load near the critical load: the note names an input.
         declare
            Near : constant Result := Frame3d_Amplify_P_Delta_Af
              ((5.0, 0.0), (100.0, 0.0), (101.0, 50.0));
         begin
            if Kind (Near.Items (1)) = None then
               Fail ("near_limit or unavailable for p close to p_cr");
            end if;
         end;
      end;
      declare
         X : constant Measured_Array := [(-120.0, 4.0), (5.0, 0.05)];
         Plain : constant El.Matrix_6_Results.Result :=
           El.Frame_Local_Geometric_Stiffness (-120.0, 5.0);
         R : constant Result :=
           Frame_Local_Geometric_Stiffness (X (1), X (2), C2);
      begin
         for I in 0 .. 5 loop
            for J in 0 .. 5 loop
               Same (R, 6 * I + J + 1, Plain.Value (I, J));
            end loop;
         end loop;
         Variance (R, X, C2);
      end;
      declare
         X : constant Measured_Array := [(0.6, 0.01), (0.8, 0.01)];
         T : Inc.Matrix_3;
         E : constant Ricemath_Frame.Error := Inc.Inclined_Rotation
           (0.6, 0.8, T);
         R : constant Result := Inclined_Rotation (X (1), X (2), C2);
         pragma Unreferenced (E);
      begin
         for I in 0 .. 2 loop
            for J in 0 .. 2 loop
               Same (R, 3 * I + J + 1, T (I) (J));
            end loop;
         end loop;
         Variance (R, X, C2);
      end;
      declare
         X : constant Measured_Array :=
           [(2.0E8, 1.0E6), (1.0E-2, 1.0E-4), (8.0E-5, 1.0E-6), (4.0, 0.01)];
         Cx : constant Correlation :=
           (Size => 4,
            Data => [for I in 1 .. 4 => [for J in 1 .. 4 =>
                       (if I = J then 1.0 elsif I + J = 5 then 0.3
                        else 0.0)]]);
      begin
         for Ends in Release_Kind loop
            declare
               Plain : constant Rel.Matrix_Result :=
                 Rel.Released_Local_Stiffness
                   (2.0E8, 1.0E-2, 8.0E-5, 4.0,
                    N.Release'Val (Release_Kind'Pos (Ends)));
               R : constant Result := Released_Local_Stiffness
                 (X (1), X (2), X (3), X (4), Ends, Cx);
            begin
               for I in 0 .. 5 loop
                  for J in 0 .. 5 loop
                     Same (R, 6 * I + J + 1, Plain.Value (I, J));
                  end loop;
               end loop;
               Variance (R, X, Cx);
            end;
         end loop;
      end;
      declare
         X : constant Measured_Array :=
           [(2.0E8, 1.0E6), (1.0E-2, 1.0E-4), (8.0E-5, 1.0E-6), (4.0, 0.01),
            (5.0E3, 100.0), (7.0E3, 100.0)];
         Plain : constant Rel.Matrix_Result :=
           Rel.Spring_Local_Stiffness (2.0E8, 1.0E-2, 8.0E-5, 4.0, 5.0E3, 7.0E3);
         R : constant Result := Spring_Local_Stiffness
           (X (1), X (2), X (3), X (4), X (5), X (6), C6);
      begin
         for I in 0 .. 5 loop
            for J in 0 .. 5 loop
               Same (R, 6 * I + J + 1, Plain.Value (I, J));
            end loop;
         end loop;
         Variance (R, X, C6);
      end;
      declare
         X : constant Measured_Array :=
           [(2.0E8, 1.0E6), (8.0E7, 1.0E6), (1.0E-2, 1.0E-4),
            (8.0E-3, 1.0E-4), (8.0E-5, 1.0E-6), (4.0, 0.01)];
         Plain : constant Rel.Matrix_Result :=
           Rel.Timoshenko_Local_Stiffness
             (2.0E8, 8.0E7, 1.0E-2, 8.0E-3, 8.0E-5, 4.0);
         R : constant Result := Timoshenko_Local_Stiffness
           (X (1), X (2), X (3), X (4), X (5), X (6), C6);
      begin
         for I in 0 .. 5 loop
            for J in 0 .. 5 loop
               Same (R, 6 * I + J + 1, Plain.Value (I, J));
            end loop;
         end loop;
         Variance (R, X, C6);
      end;
   end New_Forms;
begin
   Reference
     ((if Ada.Command_Line.Argument_Count > 0
       then Ada.Command_Line.Argument (1)
       else "tests/data/uncertain_reference.tsv"));
   Plain_Bits;
   Notes_And_Errors;
   New_Forms;
   Ada.Text_IO.Put_Line ("uncertain: ok");
end Uncertain_Tests;
