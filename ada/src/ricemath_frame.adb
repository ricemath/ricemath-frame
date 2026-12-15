package body Ricemath_Frame
  with SPARK_Mode => On
is
   function Display (Fault : Error) return String is
   begin
      case Fault.Kind is
         when Invalid_Input =>
            return "invalid input " & Fault.Name & ": " & Fault.Reason;

         when Unstable      =>
            declare
               Image : constant String := Natural'Image (Fault.Dof);
            begin
               return
                 "unstable: the stiffness matrix is singular at dof "
                 & Image (Image'First + 1 .. Image'Last);
            end;

         when No_Value      =>
            return "no value: " & Fault.Cause;

         when Success       =>
            return "";
      end case;
   end Display;
end Ricemath_Frame;
