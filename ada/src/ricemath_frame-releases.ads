with Ricemath_Frame.Element;

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Frame.Releases with SPARK_Mode => Off is
   --  Float arithmetic retains the Rust operation order.
   package El is new Element (Real, N);
   package Results is new Value_Results (N.Vector_6);
   subtype Matrix_Result is El.Matrix_6_Results.Result;
   subtype Vector_Result is Results.Result;
   --  Kxy-Kxr*(Kry/Krr), rotations 2 then 5. Consistent force/length units.
   --  Errors: e,a,i,l positive finite in order; nonfinite result.
   function Released_Local_Stiffness
     (E, A, I, L : Real; Ends : N.Release) return Matrix_Result;
   --  f[j]-ratio[j]*f[r], rotations 2 then 5. Units: force and moment.
   --  Errors: l positive finite, fef finite; nonfinite result.
   function Released_Fixed_End
     (L : Real; Fef : N.Vector_6; Ends : N.Release) return Vector_Result;
   --  phi=12EI/(G*As*l^2); bending divided by 1+phi.
   --  Units: e,g force/area, a,as area, i length^4, l length.
   --  Errors: e,g,a,a_shear,i,l positive finite; nonfinite result.
   function Timoshenko_Local_Stiffness
     (E, G, A, A_Shear, I, L : Real) return Matrix_Result
   is (El.Build
         (E,
          A,
          I,
          0.0,
          L,
          [0.0, 0.0],
          [0.0, 0.0],
          False,
          False,
          True,
          G,
          A_Shear));
   --  T' k T for the local shear matrix. Same consistent units.
   --  Errors: e,g,a,a_shear,i,start,end in order; nonfinite result.
   function Timoshenko_Global_Stiffness
     (E, G, A, A_Shear, I : Real; Start, Finish : N.Vector_2)
      return Matrix_Result
   is (El.Build
         (E, A, I, 0.0, 1.0, Start, Finish, False, True, True, G, A_Shear));
   --  K-B*(R+S)^-1*B'. Units: consistent force, length; k1,k2 moment/rad.
   --  Errors: e,a,i,l positive finite; k1,k2 nonnegative finite; overflow.
   function Spring_Local_Stiffness
     (E, A, I, L, K1, K2 : Real) return Matrix_Result;
   --  f-B*(R+S)^-1*f_r. Units: force, moment; k1,k2 moment/rad.
   --  Errors: e,i,l positive; k1,k2 nonnegative; fef finite; overflow.
   function Spring_Fixed_End
     (E, I, L, K1, K2 : Real; Fef : N.Vector_6) return Vector_Result;
end Ricemath_Frame.Releases;
