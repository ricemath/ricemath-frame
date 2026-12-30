--  Numbers with an uncertainty. A program that does not use this package
--  sees no change. Each function has the name of the plain function and one
--  Measured (value, std_dev) for each real input, in the same order. The
--  functions call the C functions that end in _propagate (link the C library).

package Ricemath_Frame.Uncertain
  with SPARK_Mode => Off
is
   Uncertain_Error : exception;
   --  An error of the call. The message names the reason.
   Unavailable     : exception;
   --  The value of an unavailable output was read.

   type Measured is record
      Value   : Long_Float;
      Std_Dev : Long_Float := 0.0;
   end record;
   --  Std_Dev 0.0 is an exact input.

   type Release_Kind is (Neither, Start, End_Release, Both);
   --  The released ends; the position is the C value 0 to 3.

   type Measured_Array is array (Positive range <>) of Measured;

   type Note_Kind is (None, Near_Limit, Not_Available);

   type Output is record
      Value   : Long_Float;
      Std_Dev : Long_Float;
      Note    : Natural;
      --  0, or kind + 256 * (input position + 1).
   end record;

   type Output_Array is array (Positive range <>) of Output;
   type Matrix is array (Positive range <>, Positive range <>) of Long_Float;

   type Result
     (Outputs : Natural;
      Inputs  : Natural)
   is record
      Items    : Output_Array (1 .. Outputs);
      Gradient : Matrix (1 .. Outputs, 1 .. Inputs);
   end record;

   type Correlation (Size : Natural) is record
      Data : Matrix (1 .. Size, 1 .. Size);
   end record;

   No_Correlation : constant Correlation (0) := (Size => 0, Data => []);
   --  Independent inputs.

   function Kind (Item : Output) return Note_Kind;
   function Input_Position (Item : Output) return Natural;
   --  The input that the note names, counted from 1; 0 when no note.
   function Image (Item : Output) return String;
   --  The text of the note: an empty string, near_limit with the input
   --  position, or unavailable.
   function Value_Of (Item : Output) return Long_Float;
   --  Raises Unavailable when the output is unavailable.

   function Frame_Local_Stiffness
     (E, A, I, L : Measured; Corr : Correlation := No_Correlation)
      return Result;
   function Fef_Uniform
     (W, L : Measured; Corr : Correlation := No_Correlation) return Result;
   function Fef_Partial_Uniform
     (W, A, B, L : Measured; Corr : Correlation := No_Correlation)
      return Result;
   function Fef_Point
     (P, A, L : Measured; Corr : Correlation := No_Correlation) return Result;
   function Fef_Couple
     (M, A, L : Measured; Corr : Correlation := No_Correlation) return Result;
   function Fef_Linear
     (W1, W2, A, B, L : Measured; Corr : Correlation := No_Correlation)
      return Result;
   function Fef_Axial_Uniform
     (N, L : Measured; Corr : Correlation := No_Correlation) return Result;
   function Fef_Axial_Point
     (P, A, L : Measured; Corr : Correlation := No_Correlation) return Result;
   function Fef_Thermal
     (E, A, I, Alpha, Dt, Dt_Grad, Depth : Measured;
      Corr                               : Correlation := No_Correlation)
      return Result;
   function Frame3d_Local_Stiffness
     (E, G, Area, Iy, Iz, J, L : Measured;
      Corr                     : Correlation := No_Correlation) return Result;
   function Frame3d_Amplify_P_Delta_Af
     (First_Order, P, P_Cr : Measured; Corr : Correlation := No_Correlation)
      return Result;
   function Frame_Local_Geometric_Stiffness
     (N, L : Measured; Corr : Correlation := No_Correlation) return Result;
   function Inclined_Rotation
     (Cos, Sin : Measured; Corr : Correlation := No_Correlation) return Result;
   function Spring_Local_Stiffness
     (E, A, I, L, K1, K2 : Measured; Corr : Correlation := No_Correlation)
      return Result;
   function Timoshenko_Local_Stiffness
     (E, G, A, A_Shear, I, L : Measured; Corr : Correlation := No_Correlation)
      return Result;
   function Released_Local_Stiffness
     (E, A, I, L : Measured;
      Ends       : Release_Kind;
      Corr       : Correlation := No_Correlation) return Result;

   --  Global matrices, projected loads and section functions. The inputs
   --  are the real arguments of the plain function in order; an array
   --  argument is written one input for each entry.
   function Frame_Global_Stiffness
     (E, A, I, S0, S1, T0, T1 : Measured; Corr : Correlation := No_Correlation)
      return Result;
   function Truss_Global_Stiffness
     (E, A, S0, S1, T0, T1 : Measured; Corr : Correlation := No_Correlation)
      return Result;
   function Frame_Global_Geometric_Stiffness
     (N, S0, S1, T0, T1 : Measured; Corr : Correlation := No_Correlation)
      return Result;
   function Frame3d_Global_Stiffness
     (E, G, Area, Iy, Iz, J, S0, S1, S2, T0, T1, T2, U0, U1, U2 : Measured;
      Corr                                                      :
        Correlation := No_Correlation) return Result;
   function Local_Load
     (Qx, Qy, S0, S1, T0, T1 : Measured; Corr : Correlation := No_Correlation)
      return Result;
   function Projected_Load
     (Qy, S0, S1, T0, T1 : Measured; Corr : Correlation := No_Correlation)
      return Result;
   function Timoshenko_Global_Stiffness
     (E, G, A, A_Shear, I, S0, S1, T0, T1 : Measured;
      Corr                                : Correlation := No_Correlation)
      return Result;
   function Released_Fixed_End
     (L, F0, F1, F2, F3, F4, F5 : Measured;
      Ends                      : Release_Kind;
      Corr                      : Correlation := No_Correlation) return Result;
   function Spring_Fixed_End
     (E, I, L, K1, K2, F0, F1, F2, F3, F4, F5 : Measured;
      Corr                                    : Correlation := No_Correlation)
      return Result;
   function Section_Forces
     (Q0, Q1, Q2, Q3, Q4, Q5, W, N, L, X : Measured;
      Corr                               : Correlation := No_Correlation)
      return Result;
   function Section_Deflection
     (D0, D1, D2, D3, D4, D5, E, I, W, L, X : Measured;
      Corr                                  : Correlation := No_Correlation)
      return Result;
   function Section_Forces_Point
     (Q0, Q1, Q2, Q3, Q4, Q5, P, A, L, X : Measured;
      Corr                               : Correlation := No_Correlation)
      return Result;
   function Section_Forces_Couple
     (Q0, Q1, Q2, Q3, Q4, Q5, M, A, L, X : Measured;
      Corr                               : Correlation := No_Correlation)
      return Result;
   function Section_Forces_Linear
     (Q0, Q1, Q2, Q3, Q4, Q5, W1, W2, A, B, L, X : Measured;
      Corr                                       : Correlation :=
        No_Correlation) return Result;
   function Section_Deflection_Point
     (D0, D1, D2, D3, D4, D5, E, I, P, A, L, X : Measured;
      Corr                                     : Correlation := No_Correlation)
      return Result;
   function Section_Deflection_Couple
     (D0, D1, D2, D3, D4, D5, E, I, M, A, L, X : Measured;
      Corr                                     : Correlation := No_Correlation)
      return Result;
   function Section_Deflection_Linear
     (D0, D1, D2, D3, D4, D5, E, I, W1, W2, A, B, L, X : Measured;
      Corr                                             : Correlation :=
        No_Correlation) return Result;
end Ricemath_Frame.Uncertain;
