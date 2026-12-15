package Ricemath_Frame
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";
   type Status_Kind is (Success, Invalid_Input, Unstable, No_Value);
   --  Length discriminants keep error text in the value without allocation.
   type Error
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Kind is
         when Invalid_Input =>
            Name   : String (1 .. Name_Length);
            Reason : String (1 .. Reason_Length);

         when Unstable =>
            Dof : Natural;

         when No_Value =>
            Cause : String (1 .. Reason_Length);

         when Success =>
            null;
      end case;
   end record;
   --  The complete Display text must fit in an Ada String.
   function Display (Fault : Error) return String
   with
     Pre =>
       (case Fault.Kind is
          when Invalid_Input =>
            Fault.Name_Length <= Natural'Last - 16
            and then Fault.Reason_Length
                     <= Natural'Last - 16 - Fault.Name_Length,
          when No_Value      => Fault.Reason_Length <= Natural'Last - 10,
          when others        => True);
   generic
      type Value_Type is private;
   package Value_Results is
      type Result
        (Kind          : Status_Kind;
         Name_Length   : Natural;
         Reason_Length : Natural)
      is record
         case Kind is
            when Success =>
               Value : Value_Type;

            when others =>
               Fault : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
   end Value_Results;
   generic
      type Real is digits <>;
   package Numerics with SPARK_Mode => Off is
      --  Floating-point values must retain the Rust operation order and bits.
      C64_Zero        : constant Long_Float := 0.0;
      C64_One         : constant Long_Float := 1.0;
      C64_Two         : constant Long_Float := 2.0;
      C64_Half        : constant Long_Float := 0.5;
      C64_Pivot_Ulps  : constant Long_Float := 1024.0;
      Zero            : constant Real := Real (C64_Zero);
      One             : constant Real := Real (C64_One);
      Two             : constant Real := Real (C64_Two);
      Half            : constant Real := Real (C64_Half);
      Epsilon         : constant Real := Real'Model_Epsilon;
      Max             : constant Real := Real'Last;
      Min_Positive    : constant Real := Two**(Real'Machine_Emin - 1);
      Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
      Pivot_Ulps      : constant Real := Real (C64_Pivot_Ulps);
      --  Node and component indices start at zero, as in Rust.
      type Real_Array is array (Natural range <>) of Real;
      type Vector_2 is array (Natural range 0 .. 1) of Real;
      type Vector_3 is array (Natural range 0 .. 2) of Real;
      type Vector_6 is array (Natural range 0 .. 5) of Real;
      type Fix_3 is array (Natural range 0 .. 2) of Boolean;
      type Release is (Neither, Start, End_Release, Both);
      type Bar is record
         Start, Finish : Natural;
         E, Area       : Real;
      end record;
      type Member is record
         Start, Finish    : Natural;
         E, Area, Inertia : Real;
         End_Releases     : Release := Neither;
      end record;
      type Support is record
         Node   : Natural;
         Fix    : Fix_3;
         Spring : Vector_3;
      end record;
      type Nodal_Load is record
         Node  : Natural;
         Force : Vector_3;
      end record;
      type Member_Load is record
         Member_Index : Natural;
         Fef          : Vector_6;
      end record;
      type Linear_Load is record
         W1, W2, A, B : Real;
      end record;
      type Node_Array is array (Natural range <>) of Vector_2;
      type Bar_Array is array (Natural range <>) of Bar;
      type Member_Array is array (Natural range <>) of Member;
      type Support_Array is array (Natural range <>) of Support;
      type Nodal_Load_Array is array (Natural range <>) of Nodal_Load;
      type Member_Load_Array is array (Natural range <>) of Member_Load;
      --  Views borrow caller arrays without allocation.
      type Node_View is access constant Node_Array;
      type Bar_View is access constant Bar_Array;
      type Member_View is access constant Member_Array;
      type Support_View is access constant Support_Array;
      type Nodal_Load_View is access constant Nodal_Load_Array;
      type Member_Load_View is access constant Member_Load_Array;
      type Truss is record
         Nodes    : not null Node_View;
         Bars     : not null Bar_View;
         Supports : not null Support_View;
         Loads    : not null Nodal_Load_View;
      end record;
      type Frame is record
         Nodes        : not null Node_View;
         Members      : not null Member_View;
         Supports     : not null Support_View;
         Loads        : not null Nodal_Load_View;
         Member_Loads : not null Member_Load_View;
      end record;
   end Numerics;
   package Float32 is new Numerics (Float);
   package Float64 is new Numerics (Long_Float);
end Ricemath_Frame;
