with Ada.Text_IO; use Ada.Text_IO;
with Ada.Long_Float_Text_IO;
with Ricemath_Frame.Uncertain; use Ricemath_Frame.Uncertain;

--  The uncertain program of docs/ada.md, section "Numbers with an uncertainty".
--  The gate builds it with the command of that page and compares the output.
procedure Uncertain_Page is
   procedure Show (Item : Output) is
   begin
      Ada.Long_Float_Text_IO.Put (Item.Value, Fore => 1, Aft => 3, Exp => 0);
      Ada.Long_Float_Text_IO.Put (Item.Std_Dev, Fore => 1, Aft => 3, Exp => 0);
      New_Line;
   end Show;

   U : constant Result :=
     Fef_Uniform ((-5.0, 0.25), (4.0, 0.1));
begin
   Put_Line ("-- value and standard deviation of each end");
   Show (U.Items (1));
   Show (U.Items (2));
   Put_Line ("-- note of the first end: '" & Image (U.Items (1)) & "'");
end Uncertain_Page;
