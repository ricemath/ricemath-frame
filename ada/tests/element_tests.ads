with AUnit.Test_Fixtures;

package Element_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay (Object : in out Test);
   procedure Properties (Object : in out Test);
   procedure Run;
end Element_Tests;
