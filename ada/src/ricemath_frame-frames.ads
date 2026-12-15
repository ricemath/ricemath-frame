generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Frames with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   type Force_Array is array (Natural range <>) of N.Vector_6;
   --  K*u=P-T'*fef; reactions from member forces and -spring*u.
   --  Units: consistent length, rotation, force and moment.
   --  Errors: model, work, disp, react in order; global unstable pivot;
   --  No_Value for nonfinite results. Work needs n*(n+1) values.
   function Frame_Solve
     (Item : N.Frame; Work, Disp, React : in out N.Real_Array) return Error;
   --  q=k*T*u+fef in local axes [N1,V1,M1,N2,V2,M2].
   --  Units: force and moment. Errors: model, disp length, out length;
   --  No_Value for nonfinite results.
   function Member_End_Forces
     (Item : N.Frame; Disp : N.Real_Array; Output : out Force_Array)
      return Error;
   --  (K+Kg)*u=P-T'*fef; tension-positive axial force per member.
   --  Units: force, length, rotation and moment. Errors: model, axial
   --  length and finite values, buffers; Unstable or No_Value.
   function Frame_Solve_With_Axial
     (Item              : N.Frame;
      Axial             : N.Real_Array;
      Work, Disp, React : in out N.Real_Array) return Error;
   --  Iterate axial=N2/2-N1/2 until max|du|/tol<=max|u|.
   --  Units as above; tol is dimensionless. Iterations is solve count.
   --  Errors: model, max_iter>=1, tol>0 finite, axial, buffers in order;
   --  Unstable; No_Value for overflow or no convergence. Starts at zero.
   function Frame_Solve_P_Delta
     (Item                     : N.Frame;
      Max_Iter                 : Natural;
      Tol                      : Real;
      Axial, Work, Disp, React : in out N.Real_Array;
      Iterations               : out Natural) return Error;
   --  Kff*uf=Pf-T'*fef-Kfc*uc for prescribed fixed displacements.
   --  Units as above. Errors: model, prescribed length, finite, fixed
   --  components, buffers in order; Unstable or No_Value.
   function Frame_Solve_Prescribed
     (Item              : N.Frame;
      Prescribed        : N.Real_Array;
      Work, Disp, React : in out N.Real_Array) return Error;
end Ricemath_Frame.Frames;
