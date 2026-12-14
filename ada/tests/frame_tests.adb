with Ada.Command_Line;
with AUnit;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;

with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Frame;

package body Frame_Tests is
   use AUnit.Assertions;
   use Ricemath_Frame;

   procedure Version_Matches_Cargo (Object : in out Test) is
      pragma Unreferenced (Object);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length >= 8 and then Line (1 .. 8) = "version " then
               Assert
                 (Line = "version = """ & Version & """", "Cargo version");
               Found := True;
               exit;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Cargo version must exist");
   end Version_Matches_Cargo;

   procedure Error_Text (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Assert
        (Display ((Invalid_Input, 1, 1, "l", "r")) = "invalid input l: r",
         "InvalidInput Display");
      Assert
        (Display ((No_Value, 0, 1, "r")) = "no value: r", "NoValue Display");
      Assert
        (Display ((Unstable, 0, 0, 4))
         = "unstable: the stiffness matrix is singular at dof 4",
         "Unstable Display");
      Assert
        (Display ((Unstable, 0, 0, 0))
         = "unstable: the stiffness matrix is singular at dof 0",
         "zero dof");
      Assert
        (Display ((Invalid_Input, 0, 0, "", "")) = "invalid input : ",
         "empty error fields");
      Assert (Display ((Success, 0, 0)) = "", "success has no error");
   end Error_Text;

   generic
      type Real is digits <>;
      with package Numbers is new Ricemath_Frame.Numerics (Real);
      Bits : Positive;
      Minimum_Exponent : Integer;
   procedure Check_Numbers;

   procedure Check_Numbers is
      use Numbers;
      package Results is new Value_Results (Real);
      Good : constant Results.Result := (Success, 0, 0, Real (2.0));
      Bad  : constant Results.Result :=
        (No_Value, 0, 1, (No_Value, 0, 1, "r"));
      Load : constant Linear_Load := (1.0, 2.0, 3.0, 4.0);
   begin
      Assert
        (Zero = 0.0 and One = 1.0 and Two = 2.0 and Half = 0.5,
         "exact constants");
      Assert (Mantissa_Digits = Bits, "significand bits");
      Assert (Epsilon = Real (2.0)**(1 - Bits), "Rust epsilon");
      Assert
        (Max = (Real (2.0) - Epsilon) * Real (2.0)**(1 - Minimum_Exponent),
         "Rust largest finite value");
      Assert
        (Min_Positive = Real (2.0)**Minimum_Exponent,
         "Rust smallest normal value");
      Assert (Pivot_Ulps = 1024.0, "Rust pivot constant");
      Assert
        (Good.Value = 2.0 and Display (Bad.Fault) = "no value: r",
         "result values");
      Assert
        (Release'Pos (Neither) = 0 and Release'Pos (Both) = 3,
         "release order");
      Assert (Load.W1 = 1.0 and Load.B = 4.0, "linear load fields");
   end Check_Numbers;

   procedure Constants_And_Types (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Single is new
        Check_Numbers (Float, Ricemath_Frame.Float32, 24, -126);
      procedure Double is new
        Check_Numbers (Long_Float, Ricemath_Frame.Float64, 53, -1022);
   begin
      Single;
      Double;
   end Constants_And_Types;
   procedure Run is
      package Caller is new AUnit.Test_Caller (Frame_Tests.Test);
      function Suite return AUnit.Test_Suites.Access_Test_Suite;
      function Suite return AUnit.Test_Suites.Access_Test_Suite is
         Result : constant AUnit.Test_Suites.Access_Test_Suite :=
           new AUnit.Test_Suites.Test_Suite;
      begin
         Result.Add_Test
           (Caller.Create
              ("Given Cargo version, When read, Then equal",
               Frame_Tests.Version_Matches_Cargo'Access));
         Result.Add_Test
           (Caller.Create
              ("Given Rust errors, When displayed, Then equal",
               Frame_Tests.Error_Text'Access));
         Result.Add_Test
           (Caller.Create
              ("Given both real types, When instantiated, Then Rust constants",
               Frame_Tests.Constants_And_Types'Access));
         return Result;
      end Suite;
      function Execute is new AUnit.Run.Test_Runner_With_Status (Suite);
      Reporter : AUnit.Reporter.Text.Text_Reporter;
      Status   : AUnit.Status;
      use type AUnit.Status;
   begin
      Status := Execute (Reporter);
      if Status /= AUnit.Success then
         Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
      end if;
   end Run;

end Frame_Tests;
