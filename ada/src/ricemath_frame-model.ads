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
   --  Check finite nodes; bar indices, E>0, area>0, distinct ends;
   --  supports then loads. Invalid_Input names the first bad slice.
   --  Springs >=0, finite, never fixed. No truss rotation or moment.
   --  Units: length, E force/length**2, area length**2, spring force/length,
   --  load force. Use consistent units. Stability requires a solve.
   function Check (Item : N.Truss) return Error;
   --  As above; members also need inertia>0 (length**4). Then check
   --  member_loads: valid member indices and finite fixed-end forces.
   --  Units: moments and rotation springs force*length. No stability test.
   --  Invalid_Input: nodes, members, supports, loads, member_loads in order.
   function Check (Item : N.Frame) return Error;
   --  work>=n*(n+1), disp=react=n. Unit: count; n*(n+1) must fit Natural.
   --  Ignore values. Invalid_Input names work, disp, react in that order.
   function Check_Slices
     (Count : Natural; Work, Disp, React : N.Real_Array) return Error;
end Ricemath_Frame.Model;
