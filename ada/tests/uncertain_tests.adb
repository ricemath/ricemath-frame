--  Numbers with an uncertainty. Run from the repository root:
--  uncertain_tests tests/data/uncertain_reference.tsv
--  Link with the C library (libricemath_frame_capi).
with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Frame;
with Ricemath_Frame.Fixed_End;
with Ricemath_Frame.Uncertain;

procedure Uncertain_Tests is
   use Ricemath_Frame.Uncertain;
   use type Ricemath_Frame.Status_Kind;
   package N renames Ricemath_Frame.Float64;
   package P is new Ricemath_Frame.Fixed_End (Long_Float, N);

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
begin
   Reference
     ((if Ada.Command_Line.Argument_Count > 0
       then Ada.Command_Line.Argument (1)
       else "tests/data/uncertain_reference.tsv"));
   Plain_Bits;
   Notes_And_Errors;
   Ada.Text_IO.Put_Line ("uncertain: ok");
end Uncertain_Tests;
