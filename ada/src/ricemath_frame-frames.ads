generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Frames with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   type Force_Array is array (Natural range <>) of N.Vector_6;
   --  K*u=P-T'*fef; reactions from member forces and -spring*u.
   --  Units: consistent length, rotation, force and moment.
   --  Errors: model, work, disp, react in order; global unstable pivot;
   --  No_Value for nonfinite results. W needs n*(n+1) values.
   function Frame_Solve
     (Item : N.Frame; W, U, Rct : in out N.Real_Array) return Error;
   --  q=k*T*u+fef in local axes [N1,V1,M1,N2,V2,M2].
   --  Units: force and moment. Errors: model, disp length, out length;
   --  No_Value for nonfinite results.
   function Member_End_Forces
     (Item : N.Frame; U : N.Real_Array; Output : out Force_Array) return Error;
end Ricemath_Frame.Frames;
