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
      Corr    : Correlation) return Result;

   function Run
     (Call    : Propagate;
      Inputs  : Measured_Array;
      Outputs : Positive;
      Corr    : Correlation) return Result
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
end Ricemath_Frame.Uncertain;
