with Ricemath_Frame.Float_Helpers;

package body Ricemath_Frame.Model
  with SPARK_Mode => Off
is
   --  Float checks reject NaN and infinity outside SPARK.
   use N;
   package H is new Float_Helpers (Real);
   function Invalid (Name, Reason : String) return Error
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);
   function Work_Len (Count : Natural) return Natural
   is (Count * (Count + 1));
   function Dofs (Item : Truss) return Natural
   is (2 * Item.Nodes'Length);
   function Dofs (Item : Frame) return Natural
   is (3 * Item.Nodes'Length);
   function Check_Nodes (Nodes : Node_Array) return Error;
   function Check_Element
     (Name          : String;
      Nodes         : Node_Array;
      Start, Finish : Natural;
      Properties    : Real_Array) return Error;
   function Check_Supports
     (Supports : Support_Array; Nodes, Components : Natural) return Error;
   function Check_Loads
     (Loads : Nodal_Load_Array; Nodes, Components : Natural) return Error;
   function Check_Nodes (Nodes : Node_Array) return Error is
   begin
      for P of Nodes loop
         for V of P loop
            if not H.Is_Finite (V) then
               return Invalid ("nodes", "every coordinate must be finite");
            end if;
         end loop;
      end loop;
      return (Success, 0, 0);
   end Check_Nodes;
   function Check_Element
     (Name          : String;
      Nodes         : Node_Array;
      Start, Finish : Natural;
      Properties    : Real_Array) return Error is
   begin
      if Start >= Nodes'Length
        or else Finish >= Nodes'Length
        or else Start = Finish
      then
         return
           Invalid (Name, "a node index is out of range, or start equals end");
      end if;
      for V of Properties loop
         if not H.Is_Finite (V) or else V <= Zero then
            return Invalid (Name, "a value must be finite and greater than 0");
         end if;
      end loop;
      if Nodes (Nodes'First + Start) = Nodes (Nodes'First + Finish) then
         return Invalid (Name, "the two end nodes are at one point");
      end if;
      return (Success, 0, 0);
   end Check_Element;
   function Check_Supports
     (Supports : Support_Array; Nodes, Components : Natural) return Error is
   begin
      for S of Supports loop
         if S.Node >= Nodes then
            return Invalid ("supports", "a node index is out of range");
         end if;
         for J in S.Spring'Range loop
            declare
               K     : constant Real := S.Spring (J);
               Fixed : constant Boolean := S.Fix (J);
            begin
               if not H.Is_Finite (K)
                 or else K < Zero
                 or else (Fixed and then K > Zero)
                 or else (J >= Components and then (Fixed or else K > Zero))
               then
                  return
                    Invalid
                      ("supports",
                       "a spring must be finite and at least 0, "
                       & "not on a fixed component, and a truss support "
                       & "has no rotation component");
               end if;
            end;
         end loop;
      end loop;
      return (Success, 0, 0);
   end Check_Supports;
   function Check_Loads
     (Loads : Nodal_Load_Array; Nodes, Components : Natural) return Error
   is
      Good : Boolean;
   begin
      for L of Loads loop
         Good := L.Node < Nodes;
         for V of L.Force loop
            Good := Good and H.Is_Finite (V);
         end loop;
         if not Good or else (Components /= 3 and then L.Force (2) /= Zero)
         then
            return
              Invalid
                ("loads",
                 "a node index is out of range, a value is not finite, "
                 & "or a truss load has a moment");
         end if;
      end loop;
      return (Success, 0, 0);
   end Check_Loads;
   function Check (Item : Truss) return Error is
      Nodes : constant Error := Check_Nodes (Item.Nodes.all);
   begin
      if Nodes.Kind /= Success then
         return Nodes;
      end if;
      for B of Item.Bars.all loop
         declare
            F : constant Error :=
              Check_Element
                ("bars", Item.Nodes.all, B.Start, B.Finish, [B.E, B.Area]);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
      end loop;
      declare
         F : constant Error :=
           Check_Supports (Item.Supports.all, Item.Nodes'Length, 2);
      begin
         if F.Kind /= Success then
            return F;
         end if;
      end;
      return Check_Loads (Item.Loads.all, Item.Nodes'Length, 2);
   end Check;
   function Check (Item : Frame) return Error is
      Nodes : constant Error := Check_Nodes (Item.Nodes.all);
   begin
      if Nodes.Kind /= Success then
         return Nodes;
      end if;
      for M of Item.Members.all loop
         declare
            F : constant Error :=
              Check_Element
                ("members",
                 Item.Nodes.all,
                 M.Start,
                 M.Finish,
                 [M.E, M.Area, M.Inertia]);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
      end loop;
      declare
         S : constant Error :=
           Check_Supports (Item.Supports.all, Item.Nodes'Length, 3);
      begin
         if S.Kind /= Success then
            return S;
         end if;
      end;
      declare
         L : constant Error :=
           Check_Loads (Item.Loads.all, Item.Nodes'Length, 3);
      begin
         if L.Kind /= Success then
            return L;
         end if;
      end;
      for L of Item.Member_Loads.all loop
         if L.Member_Index >= Item.Members'Length then
            return Invalid ("member_loads", "a member index is out of range");
         end if;
         for V of L.Fef loop
            if not H.Is_Finite (V) then
               return Invalid ("member_loads", "must be finite");
            end if;
         end loop;
      end loop;
      return (Success, 0, 0);
   end Check;
   function Check_Slices
     (Count : Natural; Work, Disp, React : Real_Array) return Error is
   begin
      if Work'Length < Work_Len (Count) then
         return Invalid ("work", "must hold at least n * (n + 1) values");
      end if;
      if Disp'Length /= Count then
         return Invalid ("disp", "must hold one value per degree of freedom");
      end if;
      if React'Length /= Count then
         return Invalid ("react", "must hold one value per degree of freedom");
      end if;
      return (Success, 0, 0);
   end Check_Slices;
end Ricemath_Frame.Model;
