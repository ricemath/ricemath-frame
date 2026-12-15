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
   function Check_Element
     (Name        : String;
      Nodes       : Node_Array;
      First, Last : Natural;
      Properties  : Real_Array) return Error;
   function Check_Element
     (Name        : String;
      Nodes       : Node_Array;
      First, Last : Natural;
      Properties  : Real_Array) return Error is
   begin
      if First >= Nodes'Length
        or else Last >= Nodes'Length
        or else First = Last
      then
         return
           Invalid (Name, "a node index is out of range, or start equals end");
      elsif (for some V of Properties => not H.Is_Finite (V) or else V <= Zero)
      then
         return Invalid (Name, "a value must be finite and greater than 0");
      elsif Nodes (Nodes'First + First) = Nodes (Nodes'First + Last) then
         return Invalid (Name, "the two end nodes are at one point");
      end if;
      return (Success, 0, 0);
   end Check_Element;
   function Check_Tail
     (Nodes, Components : Natural;
      Supports          : Support_Array;
      Loads             : Nodal_Load_Array) return Error;
   function Check_Tail
     (Nodes, Components : Natural;
      Supports          : Support_Array;
      Loads             : Nodal_Load_Array) return Error is
   begin
      for S of Supports loop
         if S.Node >= Nodes then
            return Invalid ("supports", "a node index is out of range");
         elsif (for some J in S.Spring'Range =>
                  not H.Is_Finite (S.Spring (J))
                  or else S.Spring (J) < Zero
                  or else (S.Fix (J) and then S.Spring (J) > Zero)
                  or else (J >= Components
                           and then (S.Fix (J) or else S.Spring (J) > Zero)))
         then
            return
              Invalid
                ("supports",
                 "a spring must be finite and at least 0, "
                 & "not on a fixed component, and a truss support "
                 & "has no rotation component");
         end if;
      end loop;
      for L of Loads loop
         if L.Node >= Nodes
           or else (for some V of L.Force => not H.Is_Finite (V))
           or else (Components = 2 and then L.Force (2) /= Zero)
         then
            return
              Invalid
                ("loads",
                 "a node index is out of range, a value is not finite, "
                 & "or a truss load has a moment");
         end if;
      end loop;
      return (Success, 0, 0);
   end Check_Tail;
   function Check_Nodes (Nodes : Node_Array) return Boolean
   is (for all P of Nodes => (for all V of P => H.Is_Finite (V)));
   function Check (Item : Truss) return Error is
   begin
      if not Check_Nodes (Item.Nodes.all) then
         return Invalid ("nodes", "every coordinate must be finite");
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
      return
        Check_Tail (Item.Nodes'Length, 2, Item.Supports.all, Item.Loads.all);
   end Check;
   function Check (Item : Frame) return Error is
      Tail : constant Error :=
        Check_Tail (Item.Nodes'Length, 3, Item.Supports.all, Item.Loads.all);
   begin
      if not Check_Nodes (Item.Nodes.all) then
         return Invalid ("nodes", "every coordinate must be finite");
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
      if Tail.Kind /= Success then
         return Tail;
      end if;
      for L of Item.Member_Loads.all loop
         if L.Member_Index >= Item.Members'Length then
            return Invalid ("member_loads", "a member index is out of range");
         elsif (for some V of L.Fef => not H.Is_Finite (V)) then
            return Invalid ("member_loads", "must be finite");
         end if;
      end loop;
      return (Success, 0, 0);
   end Check;
   function Check_Slices
     (Count : Natural; Work, Disp, React : Real_Array) return Error is
   begin
      if Work'Length < Work_Len (Count) then
         return Invalid ("work", "must hold at least n * (n + 1) values");
      elsif Disp'Length /= Count then
         return Invalid ("disp", "must hold one value per degree of freedom");
      elsif React'Length /= Count then
         return Invalid ("react", "must hold one value per degree of freedom");
      end if;
      return (Success, 0, 0);
   end Check_Slices;
end Ricemath_Frame.Model;
