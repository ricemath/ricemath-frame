package Ricemath_Frame with SPARK_Mode => On is
   Version : constant String := "0.1.1";

   type Status_Kind is (Success, Invalid_Input, Unstable, No_Value);
   --  Length discriminants keep error text in the value without allocation.
   type Error
     (Kind : Status_Kind := Success;
      Name_Length : Natural := 0;
      Reason_Length : Natural := 0)
   is record
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);
            Reason : String (1 .. Reason_Length);
         when Unstable =>
            Dof : Natural;
         when No_Value =>
            Cause : String (1 .. Reason_Length);
         when Success =>
            null;
      end case;
   end record;

   function Display (Fault : Error) return String;

   generic
      type Value_Type is private;
   package Value_Results is
      type Result
        (Kind : Status_Kind := Success;
         Name_Length : Natural := 0;
         Reason_Length : Natural := 0)
      is record
         case Kind is
            when Success =>
               Value : Value_Type;
            when others =>
               Fault : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
   end Value_Results;
end Ricemath_Frame;
