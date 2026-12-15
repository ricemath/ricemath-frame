generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Model with SPARK_Mode => Off is
   --  Float checks reject NaN and infinity outside SPARK.
   --  n*(n+1) workspace values. Unit: count. No error; must fit Natural.
   function Work_Len (Count : Natural) return Natural;
   --  2*nodes for [ux,uy]. Unit: count. No error; must fit Natural.
   function Dofs (Item : N.Truss) return Natural;
   --  3*nodes for [ux,uy,rz]. Unit: count. No error; must fit Natural.
   function Dofs (Item : N.Frame) return Natural;
   --  Check finite nodes, valid bar ends, E>0, area>0; supports then loads.
   --  Units: length, force. Finite springs >=0, never fixed; no rotation.
   --  No truss moment. Invalid_Input: first bad slice. No stability test.
   function Check (Item : N.Truss) return Error;
   --  As above, with inertia>0; check valid, finite member_loads last.
   --  Units: inertia length**4; moments and rotation springs force*length.
   --  Invalid_Input: nodes, members, supports, loads, member_loads in order.
   function Check (Item : N.Frame) return Error;
   --  work>=n*(n+1), disp=react=n. Unit: count; n*(n+1) must fit Natural.
   --  Ignore values. Invalid_Input names work, disp, react in that order.
   function Check_Slices
     (Count : Natural; Work, Disp, React : N.Real_Array) return Error;
end Ricemath_Frame.Model;
