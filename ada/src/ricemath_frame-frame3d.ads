generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Frame3d with SPARK_Mode => Off is
   --  Float arithmetic retains the operation order of src/frame3d.rs.
   type Vector_12 is array (Natural range 0 .. 11) of Real;
   type Matrix_12 is array (Natural range 0 .. 11) of Vector_12;
   type Axes_3 is array (Natural range 0 .. 2) of N.Vector_3;
   type Fix_6 is array (Natural range 0 .. 5) of Boolean;
   type Release_12 is array (Natural range 0 .. 11) of Boolean;
   package Matrix_Results is new Value_Results (Matrix_12);
   package Axes_Results is new Value_Results (Axes_3);
   package Real_Results is new Value_Results (Real);
   --  Prismatic space member. Units: e,g force/area; area length^2;
   --  iy,iz,j length^4. Errors come from the functions that use it.
   type Member3 is record
      Start, Finish         : Natural;
      E, G, Area, Iy, Iz, J : Real;
      Up                    : N.Vector_3;
      Release               : Release_12 := [others => False];
   end record;
   --  One node: rigid holds and linear springs. Spring is ignored when fixed.
   type Support3 is record
      Node   : Natural;
      Fixed  : Fix_6;
      Spring : N.Vector_6;
   end record;
   --  Global nodal load [Fx, Fy, Fz, Mx, My, Mz].
   type Nodal_Load3 is record
      Node : Natural;
      Load : N.Vector_6;
   end record;
   --  Local fixed-end forces on the member, twelve values.
   type Member_Load3 is record
      Member_Index : Natural;
      Fef          : Vector_12;
   end record;
   type Node_Array is array (Natural range <>) of N.Vector_3;
   type Member_Array is array (Natural range <>) of Member3;
   type Support_Array is array (Natural range <>) of Support3;
   type Load_Array is array (Natural range <>) of Nodal_Load3;
   type Member_Load_Array is array (Natural range <>) of Member_Load3;
   type Node_View is not null access constant Node_Array;
   type Member_View is not null access constant Member_Array;
   type Support_View is not null access constant Support_Array;
   type Load_View is not null access constant Load_Array;
   type Member_Load_View is not null access constant Member_Load_Array;
   type Frame3 is record
      Nodes        : Node_View;
      Members      : Member_View;
      Supports     : Support_View;
      Loads        : Load_View;
      Member_Loads : Member_Load_View;
   end record;
   type Case_View is not null access constant N.Real_Array;
   type Case_List is array (Natural range <>) of Case_View;
   type Force_Array is array (Natural range <>) of Vector_12;
   --  Rows are local x, y, z. Units: lengths in; result has no unit.
   --  Errors: nonfinite; zero length; up along the member.
   function Rotation
     (Start, Finish, Up : N.Vector_3) return Axes_Results.Result;
   --  12 x 12 local stiffness. Units: consistent force and length.
   --  Errors: e,g,area,iy,iz,j,l in order; overflow.
   function Local_Stiffness
     (E, G, Area, Iy, Iz, J, L : Real) return Matrix_Results.Result;
   --  Local stiffness rotated to global axes.
   --  Errors: geometry, then the local stiffness checks; overflow.
   function Global_Stiffness
     (E, G, Area, Iy, Iz, J : Real; Start, Finish, Up : N.Vector_3)
      return Matrix_Results.Result;
   --  First-order displacements and reactions. W needs n*(n+1), n=6*nodes.
   --  Errors: model, work, disp, react; global unstable dof; overflow.
   function Solve
     (Item : Frame3; W, U, Rct : in out N.Real_Array) return Error;
   --  Geometric-stiffness P-Delta. Count is the number of solves.
   --  Axial is tension positive, one value per member.
   --  Errors: model, max_iter, tol, axial, buffers; unstable; no convergence.
   function Solve_P_Delta_Gs
     (Item      : Frame3;
      Max_Iter  : Natural;
      Tol       : Real;
      Axial     : in out N.Real_Array;
      W, U, Rct : in out N.Real_Array;
      Count     : out Natural) return Error;
   function Solve_P_Delta
     (Item      : Frame3;
      Max_Iter  : Natural;
      Tol       : Real;
      Axial     : in out N.Real_Array;
      W, U, Rct : in out N.Real_Array;
      Count     : out Natural) return Error
   renames Solve_P_Delta_Gs;
   --  first_order / (1 - p / p_cr). Errors: first_order, p_cr, p; overflow.
   function Amplify_P_Delta_Af
     (First_Order, P, P_Cr : Real) return Real_Results.Result;
   --  Local end forces k*T*u+fef, one vector per member. Axial is elastic.
   --  Errors: model, disp, out; unstable release; overflow.
   function Member_End_Forces
     (Item : Frame3; U : N.Real_Array; Output : out Force_Array) return Error;
   --  Sum of cases times factors. Errors: cases, factors; overflow.
   function Combine
     (Cases : Case_List; Factors : N.Real_Array; Output : out N.Real_Array)
      return Error;
end Ricemath_Frame.Frame3d;
