generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Model with SPARK_Mode => Off is
   --  Float checks reject NaN and infinity outside SPARK.
   --  n*(n+1) workspace values; dimensionless, no error; must fit Natural.
   function Work_Len (Count : Natural) return Natural;
   --  2*nodes or 3*nodes; dimensionless, no error; must fit Natural.
   function Dofs (Item : N.Truss) return Natural;
   function Dofs (Item : N.Frame) return Natural;
   --  Check finite nodes, positive properties, distinct ends and indices,
   --  nonnegative springs, no fixed spring, truss rotation or moment.
   --  Consistent force/length units. Invalid_Input names the first field:
   --  nodes, bars/members, supports, loads, then frame member_loads.
   --  Frame inertia is positive; member forces finite. No mechanism test.
   function Check (Item : N.Truss) return Error;
   function Check (Item : N.Frame) return Error;
   --  work>=n*(n+1), disp=react=n; dimensionless counts as in Work_Len.
   --  Invalid_Input names the first wrong length: work, disp, react.
   function Check_Slices
     (Count : Natural; Work, Disp, React : N.Real_Array) return Error;
end Ricemath_Frame.Model;
