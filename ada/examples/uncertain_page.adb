with Ada.Text_IO; use Ada.Text_IO;
with Ada.Long_Float_Text_IO;
with Ricemath_Frame.Uncertain; use Ricemath_Frame.Uncertain;

--  The uncertain program of docs/ada.md, section "Numbers with an uncertainty".
--  The gate builds it with the command of that page and compares the output
--  with the output block of that page.
procedure Uncertain_Page is
   U : constant Result :=
     Fef_Uniform ((-5.0, 0.25), (4.0, 0.1));
begin
   Put_Line ("end  value  std_dev");
   for K in U.Items'Range loop
      Put (K'Image & " ");
      Ada.Long_Float_Text_IO.Put (U.Items (K).Value, Fore => 1, Aft => 3, Exp => 0);
      Put (" ");
      Ada.Long_Float_Text_IO.Put (U.Items (K).Std_Dev, Fore => 1, Aft => 3, Exp => 0);
      Put_Line (" " & Image (U.Items (K)));
   end loop;
end Uncertain_Page;
