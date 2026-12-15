with Ada.Characters.Handling;
with Ada.Containers;
with Ada.Direct_IO;
with Ada.IO_Exceptions;
with Ada.Strings.Fixed;
with Ada.Unchecked_Conversion;

package body Fixture_Reader is
   use Strings;
   use type Ada.Containers.Count_Type;

   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   Not_A_Number : constant Long_Float := From_Bits (16#7FF8_0000_0000_0000#);
   Infinity     : constant Long_Float := From_Bits (16#7FF0_0000_0000_0000#);

   function Fail (Name : String; Line : Positive; Why : String) return String
   is (Name
       & ":"
       & Ada.Strings.Fixed.Trim (Line'Image, Ada.Strings.Both)
       & ": "
       & Why);

   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for Index in Line'Range loop
         if Line (Index) = ASCII.HT then
            Result.Append (To_Unbounded_String (Line (First .. Index - 1)));
            First := Index + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (First .. Line'Last)));
      return Result;
   end Split;

   function Parse (Text : String; Name : String) return Table is
      Result : Table;
      First  : Positive := Text'First;
      Number : Natural := 0;

      procedure Take (Line : String);

      procedure Take (Line : String) is
         Fields : Field_Vectors.Vector;
      begin
         Number := Number + 1;
         if Line'Length > 0 and then Line (Line'First) = '#' then
            return;
         end if;
         Fields := Split (Line);
         if Result.Columns.Is_Empty then
            Result.Columns := Fields;
         elsif Fields.Length /= Result.Columns.Length then
            raise Fixture_Error
              with
                Fail
                  (Name,
                   Number,
                   "row has"
                   & Fields.Length'Image
                   & " fields, want"
                   & Result.Columns.Length'Image);
         else
            Result.Rows.Append (Fields);
         end if;
      end Take;
   begin
      for Index in Text'Range loop
         if Text (Index) = ASCII.LF then
            Take (Text (First .. Index - 1));
            First := Index + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Take (Text (First .. Text'Last));
      end if;
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Name & ": fixture has no header";
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      package Byte_IO is new Ada.Direct_IO (Character);
      File : Byte_IO.File_Type;
   begin
      Byte_IO.Open (File, Byte_IO.In_File, Path);
      declare
         Text : String (1 .. Natural (Byte_IO.Size (File)));
      begin
         for Item of Text loop
            Byte_IO.Read (File, Item);
         end loop;
         Byte_IO.Close (File);
         return Parse (Text, Path);
      end;
   exception
      when Ada.IO_Exceptions.Name_Error | Ada.IO_Exceptions.Use_Error =>
         raise Fixture_Error with Path & ": cannot read the fixture";
   end Read;

   function Row_Count (Source : Table) return Natural
   is (Natural (Source.Rows.Length));

   function Column (Source : Table; Name : String) return Natural is
   begin
      for Index in 1 .. Natural (Source.Columns.Length) loop
         if To_String (Source.Columns (Index)) = Name then
            return Index;
         end if;
      end loop;
      return 0;
   end Column;

   function Field (Source : Table; Row, Col : Positive) return String
   is (To_String (Source.Rows (Row) (Col)));

   function Is_Absent (Value : String) return Boolean
   is (Value = "-");

   function To_Float (Value : String) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Value);
      Mark  : Natural := 0;
   begin
      if Value'Length = 0 then
         raise Fixture_Error with "empty fixture float";
      elsif Lower = "nan" then
         return Not_A_Number;
      elsif Lower = "inf" or else Lower = "+inf" then
         return Infinity;
      elsif Lower = "-inf" then
         return -Infinity;
      end if;
      --  Ada needs a point before the exponent of a real number.
      for Index in Lower'Range loop
         if Lower (Index) in '.' | 'e' then
            Mark := Index;
            exit;
         end if;
      end loop;
      if Mark /= 0 and then Lower (Mark) = 'e' then
         return
           Long_Float'Value
             (Lower (Lower'First .. Mark - 1)
              & ".0"
              & Lower (Mark .. Lower'Last));
      end if;
      return Long_Float'Value (Lower);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad fixture float """ & Value & """";
   end To_Float;

   function Hex_Bits (Value : String) return Interfaces.Unsigned_64 is
   begin
      return Interfaces.Unsigned_64'Value ("16#" & Value & "#");
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad hex bits """ & Value & """";
   end Hex_Bits;
end Fixture_Reader;
