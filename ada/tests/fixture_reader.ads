--  Reader for the tab-separated fixture files of tests/fixtures/.
--  Comment lines start with "#". The first other line holds the column
--  names. A dash marks an absent field.
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with Interfaces;

package Fixture_Reader is
   Fixture_Error : exception;
   --  The message names the file and the line: "name:LINE: reason".

   type Table is private;

   function Read (Path : String) return Table;
   function Parse (Text : String; Name : String) return Table;
   function Row_Count (Source : Table) return Natural;
   --  Index of a column from 1, or 0 when the name is absent.
   function Column (Source : Table; Name : String) return Natural;
   function Field (Source : Table; Row, Col : Positive) return String;
   function Is_Absent (Value : String) return Boolean;
   --  Decimal text, nan, inf and -inf. An empty field is an error.
   function To_Float (Value : String) return Long_Float;
   function Hex_Bits (Value : String) return Interfaces.Unsigned_64;

private
   package Strings renames Ada.Strings.Unbounded;
   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Strings.Unbounded_String, Strings."=");
   package Row_Vectors is new
     Ada.Containers.Vectors
       (Positive,
        Field_Vectors.Vector,
        Field_Vectors."=");
   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   function Fail (Name : String; Line : Positive; Why : String) return String;
   function Split (Line : String) return Field_Vectors.Vector;
end Fixture_Reader;
