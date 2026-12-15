generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Model with SPARK_Mode => Off is
   --  Float checks reject NaN and infinity outside SPARK.
   --  n*(n+1) workspace values, dimensionless. No error value.
   --  The count and product must fit in Natural.
   function Work_Len (Count : Natural) return Natural;
   --  2*nodes or 3*nodes degrees of freedom, dimensionless. No error value.
   --  The product must fit in Natural.
   function Dofs (Item : N.Truss) return Natural;
   function Dofs (Item : N.Frame) return Natural;
   --  Check finite nodes; positive E, area; distinct indices and positions;
   --  nonnegative springs; no fixed spring, truss rotation or moment.
   --  Units: consistent force and length. Invalid_Input names the first
   --  bad field in nodes, bars, supports, loads order; no mechanism test.
   function Check (Item : N.Truss) return Error;
   --  As above, with positive inertia and finite member forces.
   --  Units: consistent force and length. Invalid_Input order: nodes,
   --  members, supports, loads, member_loads; no mechanism test.
   function Check (Item : N.Frame) return Error;
   --  work>=n*(n+1), disp=n, react=n. Counts are dimensionless.
   --  Same count bounds as Work_Len. Invalid_Input names the first wrong
   --  length in work, disp, react order. Values are not inspected.
   function Check_Slices
     (Count : Natural; Work, Disp, React : N.Real_Array) return Error;
end Ricemath_Frame.Model;
