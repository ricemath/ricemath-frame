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
   --  Finite nodes, positive properties, distinct ends, valid indices;
   --  springs >= 0; no fixed spring, truss rotation or moment.
   --  Force/length units. Invalid_Input: nodes, bars/members, supports,
   --  loads, member_loads, in order. No mechanism test.
   function Check (Item : N.Truss) return Error;
   function Check (Item : N.Frame) return Error;
   --  work>=n*(n+1), disp=react=n; Invalid_Input in that order. Counts only.
   function Check_Slices
     (Count : Natural; Work, Disp, React : N.Real_Array) return Error;
end Ricemath_Frame.Model;
