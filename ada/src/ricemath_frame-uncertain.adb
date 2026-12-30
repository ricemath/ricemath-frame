with Interfaces.C;
with System;

package body Ricemath_Frame.Uncertain
  with SPARK_Mode => Off
is
   use type Interfaces.C.int;

   type Detail_Record is record
      Code           : Interfaces.C.int := 0;
      Set            : Interfaces.C.int := 0;
      Expected       : Long_Long_Integer := 0;
      Found          : Long_Long_Integer := 0;
      Index          : Long_Long_Integer := 0;
      Expected_Value : Long_Float := 0.0;
      Found_Value    : Long_Float := 0.0;
      Field          : Interfaces.C.char_array (1 .. 32) :=
        [others => Interfaces.C.nul];
      Reason         : Interfaces.C.char_array (1 .. 128) :=
        [others => Interfaces.C.nul];
   end record
   with Convention => C;

   type Propagate is
     access function
       (Value,
        Std_Dev,
        Corr,
        Out_Value,
        Out_Std_Dev,
        Out_Note,
        Out_Grad,
        Detail : System.Address) return Interfaces.C.int
   with Convention => C;

   type Propagate_Released is
     access function
       (Value, Std_Dev, Corr                               : System.Address;
        Release                                            : Interfaces.C.int;
        Out_Value, Out_Std_Dev, Out_Note, Out_Grad, Detail : System.Address)
        return Interfaces.C.int
   with Convention => C;

   function Frame_Local_Stiffness_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_frame_local_stiffness_propagate";
   function Fef_Uniform_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_fef_uniform_propagate";
   function Fef_Partial_Uniform_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_fef_partial_uniform_propagate";
   function Fef_Point_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_fef_point_propagate";
   function Fef_Couple_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_fef_couple_propagate";
   function Fef_Linear_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_fef_linear_propagate";
   function Fef_Axial_Uniform_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_fef_axial_uniform_propagate";
   function Fef_Axial_Point_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_fef_axial_point_propagate";

   function Fef_Thermal_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_fef_thermal_propagate";
   function Frame3d_Local_Stiffness_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_frame3d_local_stiffness_propagate";
   function Frame3d_Amplify_P_Delta_Af_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_frame3d_amplify_p_delta_af_propagate";
   function Frame_Local_Geometric_Stiffness_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_frame_local_geometric_stiffness_propagate";
   function Inclined_Rotation_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_inclined_rotation_propagate";
   function Spring_Local_Stiffness_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_spring_local_stiffness_propagate";
   function Timoshenko_Local_Stiffness_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_timoshenko_local_stiffness_propagate";
   function Released_Local_Stiffness_C
     (Value, Std_Dev, Corr                               : System.Address;
      Release                                            : Interfaces.C.int;
      Out_Value, Out_Std_Dev, Out_Note, Out_Grad, Detail : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_released_local_stiffness_propagate";

   function Frame_Global_Stiffness_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_frame_global_stiffness_propagate";
   function Truss_Global_Stiffness_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_truss_global_stiffness_propagate";
   function Frame_Global_Geometric_Stiffness_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_frame_global_geometric_stiffness_propagate";
   function Frame3d_Global_Stiffness_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_frame3d_global_stiffness_propagate";
   function Local_Load_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_local_load_propagate";
   function Projected_Load_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_projected_load_propagate";
   function Timoshenko_Global_Stiffness_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_timoshenko_global_stiffness_propagate";
   function Released_Fixed_End_C
     (Value, Std_Dev, Corr                               : System.Address;
      Release                                            : Interfaces.C.int;
      Out_Value, Out_Std_Dev, Out_Note, Out_Grad, Detail : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_released_fixed_end_propagate";
   function Spring_Fixed_End_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_spring_fixed_end_propagate";
   function Section_Forces_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_section_forces_propagate";
   function Section_Deflection_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_section_deflection_propagate";
   function Section_Forces_Point_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_section_forces_point_propagate";
   function Section_Forces_Couple_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_section_forces_couple_propagate";
   function Section_Forces_Linear_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_section_forces_linear_propagate";
   function Section_Deflection_Point_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_section_deflection_point_propagate";
   function Section_Deflection_Couple_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_section_deflection_couple_propagate";
   function Section_Deflection_Linear_C
     (Value,
      Std_Dev,
      Corr,
      Out_Value,
      Out_Std_Dev,
      Out_Note,
      Out_Grad,
      Detail : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_frame_section_deflection_linear_propagate";

   function Kind (Item : Output) return Note_Kind is
   begin
      case Item.Note mod 256 is
         when 1      =>
            return Near_Limit;

         when 2      =>
            return Not_Available;

         when others =>
            return None;
      end case;
   end Kind;

   function Input_Position (Item : Output) return Natural is
   begin
      return Item.Note / 256;
   end Input_Position;

   function Image (Item : Output) return String is
   begin
      case Kind (Item) is
         when None          =>
            return "";

         when Near_Limit    =>
            return "near_limit: input" & Natural'Image (Input_Position (Item));

         when Not_Available =>
            return "unavailable";
      end case;
   end Image;

   function Value_Of (Item : Output) return Long_Float is
   begin
      if Kind (Item) = Not_Available then
         raise Unavailable with "unavailable: no correct std_dev exists";
      end if;
      return Item.Value;
   end Value_Of;

   function Run
     (Call    : Propagate;
      Inputs  : Measured_Array;
      Outputs : Positive;
      Corr    : Correlation;
      Call_R  : Propagate_Released := null;
      Release : Interfaces.C.int := 0) return Result;

   function Run
     (Call    : Propagate;
      Inputs  : Measured_Array;
      Outputs : Positive;
      Corr    : Correlation;
      Call_R  : Propagate_Released := null;
      Release : Interfaces.C.int := 0) return Result
   is
      N      : constant Natural := Inputs'Length;
      Value  : array (1 .. N) of aliased Long_Float;
      Sd     : array (1 .. N) of aliased Long_Float;
      Out_V  : array (1 .. Outputs) of aliased Long_Float;
      Out_S  : array (1 .. Outputs) of aliased Long_Float;
      Out_N  : array (1 .. Outputs) of aliased Interfaces.C.int;
      Grad   : Matrix (1 .. Outputs, 1 .. N);
      Detail : aliased Detail_Record;
      Link   : System.Address := System.Null_Address;
      Code   : Interfaces.C.int;
   begin
      for K in 1 .. N loop
         Value (K) := Inputs (Inputs'First + K - 1).Value;
         Sd (K) := Inputs (Inputs'First + K - 1).Std_Dev;
      end loop;
      if Corr.Size /= 0 then
         Link := Corr.Data'Address;
      end if;
      if Call_R /= null then
         Code :=
           Call_R
             (Value'Address,
              Sd'Address,
              Link,
              Release,
              Out_V'Address,
              Out_S'Address,
              Out_N'Address,
              Grad'Address,
              Detail'Address);
      else
         Code :=
           Call
             (Value'Address,
              Sd'Address,
              Link,
              Out_V'Address,
              Out_S'Address,
              Out_N'Address,
              Grad'Address,
              Detail'Address);
      end if;
      if Code /= 0 then
         raise Uncertain_Error
           with
             Interfaces.C.To_Ada (Detail.Reason)
             & " (status"
             & Interfaces.C.int'Image (Code)
             & ")";
      end if;
      return R : Result (Outputs, N) do
         for K in 1 .. Outputs loop
            R.Items (K) :=
              (Value   => Out_V (K),
               Std_Dev => Out_S (K),
               Note    => Natural (Out_N (K)));
            for J in 1 .. N loop
               R.Gradient (K, J) := Grad (K, J);
            end loop;
         end loop;
      end return;
   end Run;

   function Frame_Local_Stiffness
     (E, A, I, L : Measured; Corr : Correlation := No_Correlation)
      return Result is
   begin
      return Run (Frame_Local_Stiffness_C'Access, [E, A, I, L], 36, Corr);
   end Frame_Local_Stiffness;

   function Fef_Uniform
     (W, L : Measured; Corr : Correlation := No_Correlation) return Result is
   begin
      return Run (Fef_Uniform_C'Access, [W, L], 6, Corr);
   end Fef_Uniform;

   function Fef_Partial_Uniform
     (W, A, B, L : Measured; Corr : Correlation := No_Correlation)
      return Result is
   begin
      return Run (Fef_Partial_Uniform_C'Access, [W, A, B, L], 6, Corr);
   end Fef_Partial_Uniform;

   function Fef_Point
     (P, A, L : Measured; Corr : Correlation := No_Correlation) return Result
   is
   begin
      return Run (Fef_Point_C'Access, [P, A, L], 6, Corr);
   end Fef_Point;

   function Fef_Couple
     (M, A, L : Measured; Corr : Correlation := No_Correlation) return Result
   is
   begin
      return Run (Fef_Couple_C'Access, [M, A, L], 6, Corr);
   end Fef_Couple;

   function Fef_Linear
     (W1, W2, A, B, L : Measured; Corr : Correlation := No_Correlation)
      return Result is
   begin
      return Run (Fef_Linear_C'Access, [W1, W2, A, B, L], 6, Corr);
   end Fef_Linear;

   function Fef_Axial_Uniform
     (N, L : Measured; Corr : Correlation := No_Correlation) return Result is
   begin
      return Run (Fef_Axial_Uniform_C'Access, [N, L], 6, Corr);
   end Fef_Axial_Uniform;

   function Fef_Axial_Point
     (P, A, L : Measured; Corr : Correlation := No_Correlation) return Result
   is
   begin
      return Run (Fef_Axial_Point_C'Access, [P, A, L], 6, Corr);
   end Fef_Axial_Point;
   function Fef_Thermal
     (E, A, I, Alpha, Dt, Dt_Grad, Depth : Measured;
      Corr                               : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Fef_Thermal_C'Access,
           [E, A, I, Alpha, Dt, Dt_Grad, Depth],
           6,
           Corr);
   end Fef_Thermal;

   function Frame3d_Local_Stiffness
     (E, G, Area, Iy, Iz, J, L : Measured;
      Corr                     : Correlation := No_Correlation) return Result
   is
   begin
      return
        Run
          (Frame3d_Local_Stiffness_C'Access,
           [E, G, Area, Iy, Iz, J, L],
           144,
           Corr);
   end Frame3d_Local_Stiffness;

   function Frame3d_Amplify_P_Delta_Af
     (First_Order, P, P_Cr : Measured; Corr : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Frame3d_Amplify_P_Delta_Af_C'Access,
           [First_Order, P, P_Cr],
           1,
           Corr);
   end Frame3d_Amplify_P_Delta_Af;

   function Frame_Local_Geometric_Stiffness
     (N, L : Measured; Corr : Correlation := No_Correlation) return Result is
   begin
      return Run (Frame_Local_Geometric_Stiffness_C'Access, [N, L], 36, Corr);
   end Frame_Local_Geometric_Stiffness;

   function Inclined_Rotation
     (Cos, Sin : Measured; Corr : Correlation := No_Correlation) return Result
   is
   begin
      return Run (Inclined_Rotation_C'Access, [Cos, Sin], 9, Corr);
   end Inclined_Rotation;

   function Spring_Local_Stiffness
     (E, A, I, L, K1, K2 : Measured; Corr : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run (Spring_Local_Stiffness_C'Access, [E, A, I, L, K1, K2], 36, Corr);
   end Spring_Local_Stiffness;

   function Timoshenko_Local_Stiffness
     (E, G, A, A_Shear, I, L : Measured; Corr : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Timoshenko_Local_Stiffness_C'Access,
           [E, G, A, A_Shear, I, L],
           36,
           Corr);
   end Timoshenko_Local_Stiffness;

   function Released_Local_Stiffness
     (E, A, I, L : Measured;
      Ends       : Release_Kind;
      Corr       : Correlation := No_Correlation) return Result is
   begin
      return
        Run
          (null,
           [E, A, I, L],
           36,
           Corr,
           Released_Local_Stiffness_C'Access,
           Release_Kind'Pos (Ends));
   end Released_Local_Stiffness;

   function Frame_Global_Stiffness
     (E, A, I, S0, S1, T0, T1 : Measured; Corr : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Frame_Global_Stiffness_C'Access,
           [E, A, I, S0, S1, T0, T1],
           36,
           Corr);
   end Frame_Global_Stiffness;

   function Truss_Global_Stiffness
     (E, A, S0, S1, T0, T1 : Measured; Corr : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Truss_Global_Stiffness_C'Access, [E, A, S0, S1, T0, T1], 16, Corr);
   end Truss_Global_Stiffness;

   function Frame_Global_Geometric_Stiffness
     (N, S0, S1, T0, T1 : Measured; Corr : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Frame_Global_Geometric_Stiffness_C'Access,
           [N, S0, S1, T0, T1],
           36,
           Corr);
   end Frame_Global_Geometric_Stiffness;

   function Frame3d_Global_Stiffness
     (E, G, Area, Iy, Iz, J, S0, S1, S2, T0, T1, T2, U0, U1, U2 : Measured;
      Corr                                                      :
        Correlation := No_Correlation) return Result is
   begin
      return
        Run
          (Frame3d_Global_Stiffness_C'Access,
           [E, G, Area, Iy, Iz, J, S0, S1, S2, T0, T1, T2, U0, U1, U2],
           144,
           Corr);
   end Frame3d_Global_Stiffness;

   function Local_Load
     (Qx, Qy, S0, S1, T0, T1 : Measured; Corr : Correlation := No_Correlation)
      return Result is
   begin
      return Run (Local_Load_C'Access, [Qx, Qy, S0, S1, T0, T1], 2, Corr);
   end Local_Load;

   function Projected_Load
     (Qy, S0, S1, T0, T1 : Measured; Corr : Correlation := No_Correlation)
      return Result is
   begin
      return Run (Projected_Load_C'Access, [Qy, S0, S1, T0, T1], 2, Corr);
   end Projected_Load;

   function Timoshenko_Global_Stiffness
     (E, G, A, A_Shear, I, S0, S1, T0, T1 : Measured;
      Corr                                : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Timoshenko_Global_Stiffness_C'Access,
           [E, G, A, A_Shear, I, S0, S1, T0, T1],
           36,
           Corr);
   end Timoshenko_Global_Stiffness;

   function Released_Fixed_End
     (L, F0, F1, F2, F3, F4, F5 : Measured;
      Ends                      : Release_Kind;
      Corr                      : Correlation := No_Correlation) return Result
   is
   begin
      return
        Run
          (null,
           [L, F0, F1, F2, F3, F4, F5],
           6,
           Corr,
           Released_Fixed_End_C'Access,
           Release_Kind'Pos (Ends));
   end Released_Fixed_End;

   function Spring_Fixed_End
     (E, I, L, K1, K2, F0, F1, F2, F3, F4, F5 : Measured;
      Corr                                    : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Spring_Fixed_End_C'Access,
           [E, I, L, K1, K2, F0, F1, F2, F3, F4, F5],
           6,
           Corr);
   end Spring_Fixed_End;

   function Section_Forces
     (Q0, Q1, Q2, Q3, Q4, Q5, W, N, L, X : Measured;
      Corr                               : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Section_Forces_C'Access,
           [Q0, Q1, Q2, Q3, Q4, Q5, W, N, L, X],
           3,
           Corr);
   end Section_Forces;

   function Section_Deflection
     (D0, D1, D2, D3, D4, D5, E, I, W, L, X : Measured;
      Corr                                  : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Section_Deflection_C'Access,
           [D0, D1, D2, D3, D4, D5, E, I, W, L, X],
           2,
           Corr);
   end Section_Deflection;

   function Section_Forces_Point
     (Q0, Q1, Q2, Q3, Q4, Q5, P, A, L, X : Measured;
      Corr                               : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Section_Forces_Point_C'Access,
           [Q0, Q1, Q2, Q3, Q4, Q5, P, A, L, X],
           3,
           Corr);
   end Section_Forces_Point;

   function Section_Forces_Couple
     (Q0, Q1, Q2, Q3, Q4, Q5, M, A, L, X : Measured;
      Corr                               : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Section_Forces_Couple_C'Access,
           [Q0, Q1, Q2, Q3, Q4, Q5, M, A, L, X],
           3,
           Corr);
   end Section_Forces_Couple;

   function Section_Forces_Linear
     (Q0, Q1, Q2, Q3, Q4, Q5, W1, W2, A, B, L, X : Measured;
      Corr                                       : Correlation :=
        No_Correlation) return Result is
   begin
      return
        Run
          (Section_Forces_Linear_C'Access,
           [Q0, Q1, Q2, Q3, Q4, Q5, W1, W2, A, B, L, X],
           3,
           Corr);
   end Section_Forces_Linear;

   function Section_Deflection_Point
     (D0, D1, D2, D3, D4, D5, E, I, P, A, L, X : Measured;
      Corr                                     : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Section_Deflection_Point_C'Access,
           [D0, D1, D2, D3, D4, D5, E, I, P, A, L, X],
           2,
           Corr);
   end Section_Deflection_Point;

   function Section_Deflection_Couple
     (D0, D1, D2, D3, D4, D5, E, I, M, A, L, X : Measured;
      Corr                                     : Correlation := No_Correlation)
      return Result is
   begin
      return
        Run
          (Section_Deflection_Couple_C'Access,
           [D0, D1, D2, D3, D4, D5, E, I, M, A, L, X],
           2,
           Corr);
   end Section_Deflection_Couple;

   function Section_Deflection_Linear
     (D0, D1, D2, D3, D4, D5, E, I, W1, W2, A, B, L, X : Measured;
      Corr                                             : Correlation :=
        No_Correlation) return Result is
   begin
      return
        Run
          (Section_Deflection_Linear_C'Access,
           [D0, D1, D2, D3, D4, D5, E, I, W1, W2, A, B, L, X],
           2,
           Corr);
   end Section_Deflection_Linear;
end Ricemath_Frame.Uncertain;
