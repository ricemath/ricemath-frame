generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Model with SPARK_Mode => Off is
   --  Float checks reject NaN and infinity outside SPARK.

   --  Return n*(n+1) workspace values. Units: dimensionless count.
   --  No error value. The sum and product must fit Natural.
   function Work_Len (Count : Natural) return Natural;

   --  Return 2*nodes for [ux, uy]. Units: dimensionless count.
   --  No error value. The product must fit Natural.
   function Dofs (Item : N.Truss) return Natural;

   --  Return 3*nodes for [ux, uy, rz]. Units: dimensionless count.
   --  No error value. The product must fit Natural.
   function Dofs (Item : N.Frame) return Natural;

   --  Check finite nodes; each bar's indices, finite E>0 and area>0;
   --  then distinct end coordinates, supports and loads.
   --  Springs are finite and >=0; no fixed spring or rotation.
   --  Load indices must be valid and load values finite.
   --  Units: coordinates length, E force/length**2, area length**2,
   --  springs force/length, loads force; the truss moment must be zero.
   --  Invalid_Input names nodes, bars, supports, loads in that order.
   --  A mechanism needs a solve; Check does not test stability.
   function Check (Item : N.Truss) return Error;

   --  Check finite nodes; each member's indices, finite E>0, area>0,
   --  inertia>0, distinct ends; then supports, loads and member loads.
   --  Load indices must be valid and load values finite.
   --  Units as above, plus inertia length**4, moments force*length,
   --  and rotational spring stiffness force*length. Use consistent units.
   --  Springs are finite and >=0; no fixed spring. Invalid_Input names nodes,
   --  supports, loads, member_loads in that order. No stability test.
   function Check (Item : N.Frame) return Error;

   --  Check work>=n*(n+1), disp=react=n. Units: dimensionless counts.
   --  Values are not read. Invalid_Input names work, disp, react in order.
   --  Count has the same range requirements as Work_Len.
   function Check_Slices
     (Count : Natural; Work, Disp, React : N.Real_Array) return Error;
end Ricemath_Frame.Model;
