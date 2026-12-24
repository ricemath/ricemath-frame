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
end Ricemath_Frame.Uncertain;
