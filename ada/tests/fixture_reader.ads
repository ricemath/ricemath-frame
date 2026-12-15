--  Test code: reads the tab-separated fixture files of tests/fixtures/
--  with the rules of tests/common/ and go/internal/fixture/.
with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package Fixture_Reader is
   Fixture_Error : exception;
   --  The message of the exception names the file and the line.

   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Natural, String);
   package Float_Vectors is new
     Ada.Containers.Vectors (Natural, Long_Float);

   function Quiet_Nan return Long_Float;
   function Infinity return Long_Float;

   --  A number; "-" is absent (Present = False); nan and inf are accepted.
   procedure Parse
     (Field : String; Value : out Long_Float; Present : out Boolean);

   function Split (Line : String; Separator : Character)
     return Field_Vectors.Vector;

   --  The rows after the column line, the comment lines skipped.
   --  A row with another field count raises Fixture_Error.
   function Read_Rows (Path : String) return Field_Vectors.Vector;
   --  Field_Vectors.Vector items are the raw tab-separated lines.

   --  One data row of a values file (the layout of tests/common/).
   type Row is record
      Function_Name : Unbounded_String;
      Args          : Float_Vectors.Vector;
      Error         : Unbounded_String;  --  empty for a value row
      O, Scale, K   : Long_Float;
      X             : Long_Float;
      Has_X         : Boolean;
   end record;
   function Decode (Line : String; Where : String) return Row;
   function Count_Rows (Path : String) return Natural;
end Fixture_Reader;
