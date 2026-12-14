with Ada.Command_Line;
with AUnit;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Frame_Tests;

procedure Run_Tests is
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
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
   use type AUnit.Status;
begin
   Status := Run (Reporter);
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
