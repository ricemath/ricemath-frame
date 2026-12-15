with Ada.Characters.Handling;
with Ada.Exceptions;
with Ada.Unchecked_Conversion;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;

package body Fixture_Reader is
   use Interfaces;

   function Quiet_Nan return Long_Float is
      function Cast is new Ada.Unchecked_Conversion (Unsigned_64, Long_Float);
   begin
      return Cast (16#7FF8_0000_0000_0000#);
   end Quiet_Nan;

   function Infinity return Long_Float is
      function Cast is new Ada.Unchecked_Conversion (Unsigned_64, Long_Float);
   begin
      return Cast (16#7FF0_0000_0000_0000#);
   end Infinity;

   procedure Parse
     (Field : String; Value : out Long_Float; Present : out Boolean)
   is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Field);
   begin
      Present := Field /= "-";
      Value := 0.0;
      if not Present then
         return;
      elsif Lower = "nan" or else Lower = "+nan" or else Lower = "-nan" then
         Value := Quiet_Nan;
      elsif Lower in "inf" | "+inf" | "infinity" | "+infinity" then
         Value := Infinity;
      elsif Lower in "-inf" | "-infinity" then
         Value := -Infinity;
      else
         Value := Long_Float'Value (Field);
      end if;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number """ & Field & """";
   end Parse;

   function Split (Line : String; Separator : Character)
     return Field_Vectors.Vector
   is
      Result : Field_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Separator then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   function Read_Rows (Path : String) return Field_Vectors.Vector is
      File    : Ada.Text_IO.File_Type;
      Result  : Field_Vectors.Vector;
      Columns : Natural := 0;
      Number  : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif Columns = 0 then
               Columns := Natural (Split (Line, ASCII.HT).Length);
            elsif Natural (Split (Line, ASCII.HT).Length) /= Columns then
               Ada.Text_IO.Close (File);
               raise Fixture_Error with
                 Path & ":"
                 & Ada.Strings.Fixed.Trim (Number'Image, Ada.Strings.Both)
                 & ": row has another field count than the header";
            else
               Result.Append (Line);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Columns = 0 then
         raise Fixture_Error with Path & ": no header";
      end if;
      return Result;
   end Read_Rows;

   function Count_Rows (Path : String) return Natural is
     (Natural (Read_Rows (Path).Length));

   function Decode (Line : String; Where : String) return Row is
      F      : constant Field_Vectors.Vector := Split (Line, ASCII.HT);
      Result : Row;
      Dummy  : Boolean;
      Value  : Long_Float;
      Here   : Boolean;
   begin
      if Natural (F.Length) /= 9 then
         raise Fixture_Error with Where & ": a row needs 9 fields";
      end if;
      Result.Function_Name := To_Unbounded_String (F (0));
      if F (1) /= "-" then
         for Item of Split (F (1), ',') loop
            Parse (Item, Value, Here);
            Result.Args.Append (Value);
         end loop;
      end if;
      Result.Error :=
        To_Unbounded_String (if F (2) = "-" then "" else F (2));
      Parse (F (3), Result.O, Dummy);
      Parse (F (4), Result.Scale, Dummy);
      Parse (F (5), Result.K, Dummy);
      Parse (F (6), Result.X, Result.Has_X);
      return Result;
   exception
      when E : Fixture_Error =>
         raise Fixture_Error with
           Where & ": " & Ada.Exceptions.Exception_Message (E);
   end Decode;
end Fixture_Reader;
