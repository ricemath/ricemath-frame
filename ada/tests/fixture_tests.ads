with AUnit.Test_Fixtures;

package Fixture_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Row_Counts (Object : in out Test);
   procedure Bad_Rows (Object : in out Test);
   procedure Values_And_Rules (Object : in out Test);
   procedure Libm_Bits (Object : in out Test);
   procedure Run;
end Fixture_Tests;
