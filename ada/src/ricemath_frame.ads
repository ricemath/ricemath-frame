package Ricemath_Frame
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   type Status_Kind is (Success, Invalid_Input, Unstable, No_Value);
   --  Length discriminants keep error text in the value without allocation.
   type Error
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Kind is
         when Invalid_Input =>
            Name   : String (1 .. Name_Length);
            Reason : String (1 .. Reason_Length);

         when Unstable =>
            Dof : Natural;

         when No_Value =>
            Cause : String (1 .. Reason_Length);

         when Success =>
            null;
      end case;
   end record;

   --  The complete Display text must fit in an Ada String.
   function Display (Fault : Error) return String
   with
     Pre =>
       (case Fault.Kind is
          when Invalid_Input =>
            Fault.Name_Length <= Natural'Last - 16
            and then Fault.Reason_Length
                     <= Natural'Last - 16 - Fault.Name_Length,
          when No_Value      => Fault.Reason_Length <= Natural'Last - 10,
          when others        => True);

   generic
      type Value_Type is private;
   package Value_Results is
      type Result
        (Kind          : Status_Kind;
         Name_Length   : Natural;
         Reason_Length : Natural)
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
