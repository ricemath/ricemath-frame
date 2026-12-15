with Ricemath_Frame.Float_Helpers;

package body Ricemath_Frame.Model
  with SPARK_Mode => Off
is
   use N;
   package H is new Float_Helpers (Real);
   function Invalid (Name, Reason : String) return Error
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);
   function Work_Len (Count : Natural) return Natural
   is (Count * (Count + 1));
   function Dofs (Mdl : Truss) return Natural
   is (2 * Mdl.Nodes'Length);
   function Dofs (Mdl : Frame) return Natural
   is (3 * Mdl.Nodes'Length);
   function Elem
     (Name        : String;
      Nodes       : Node_Array;
      First, Last : Natural;
      Properties  : Real_Array) return Error
   is (if First >= Nodes'Length
         or else Last >= Nodes'Length
         or else First = Last
       then Invalid (Name, "a node index is out of range, or start equals end")
       elsif (for some V of Properties =>
                not H.Is_Finite (V) or else V <= Zero)
       then Invalid (Name, "a value must be finite and greater than 0")
       elsif Nodes (Nodes'First + First) = Nodes (Nodes'First + Last)
       then Invalid (Name, "the two end nodes are at one point")
       else (Success, 0, 0));
   function Tail
     (Nn, C : Natural; Ss : Support_Array; Ls : Nodal_Load_Array) return Error;
   function Tail
     (Nn, C : Natural; Ss : Support_Array; Ls : Nodal_Load_Array) return Error
   is
   begin
      for S of Ss loop
         if S.Node >= Nn then
            return Invalid ("supports", "a node index is out of range");
         elsif (for some J in S.Spring'Range =>
                  not H.Is_Finite (S.Spring (J))
                  or else S.Spring (J) < Zero
                  or else (S.Fix (J) and then S.Spring (J) > Zero)
                  or else (J >= C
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
      for L of Ls loop
         if L.Node >= Nn
           or else (for some V of L.Force => not H.Is_Finite (V))
           or else (C = 2 and then L.Force (2) /= Zero)
         then
            return
              Invalid
                ("loads",
                 "a node index is out of range, a value is not finite, "
                 & "or a truss load has a moment");
         end if;
      end loop;
      return (Success, 0, 0);
   end Tail;
   function Check_Nodes (Nodes : Node_Array) return Boolean
   is (for all P of Nodes => (for all V of P => H.Is_Finite (V)));
   function Check (Mdl : Truss) return Error is
   begin
      if not Check_Nodes (Mdl.Nodes.all) then
         return Invalid ("nodes", "every coordinate must be finite");
      end if;
      for B of Mdl.Bars.all loop
         declare
            F : constant Error :=
              Elem ("bars", Mdl.Nodes.all, B.Start, B.Finish, [B.E, B.Area]);
         begin
            if F.Kind /= Success then
               return F;
            end if;
         end;
      end loop;
      return Tail (Mdl.Nodes'Length, 2, Mdl.Supports.all, Mdl.Loads.all);
   end Check;
   function Check (Mdl : Frame) return Error is
   begin
      if not Check_Nodes (Mdl.Nodes.all) then
         return Invalid ("nodes", "every coordinate must be finite");
      end if;
      for M of Mdl.Members.all loop
         declare
            F : constant Error :=
              Elem
                ("members",
                 Mdl.Nodes.all,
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
         Tail : constant Error :=
           Tail (Mdl.Nodes'Length, 3, Mdl.Supports.all, Mdl.Loads.all);
      begin
         if Tail.Kind /= Success then
            return Tail;
         end if;
      end;
      for L of Mdl.Member_Loads.all loop
         if L.Member_Index >= Mdl.Members'Length then
            return Invalid ("member_loads", "a member index is out of range");
         elsif (for some V of L.Fef => not H.Is_Finite (V)) then
            return Invalid ("member_loads", "must be finite");
         end if;
      end loop;
      return (Success, 0, 0);
   end Check;
   function Check_Slices
     (Count : Natural; Work, Disp, React : Real_Array) return Error
   is (if Work'Length < Work_Len (Count)
       then Invalid ("work", "must hold at least n * (n + 1) values")
       elsif Disp'Length /= Count
       then Invalid ("disp", "must hold one value per degree of freedom")
       elsif React'Length /= Count
       then Invalid ("react", "must hold one value per degree of freedom")
       else (Success, 0, 0));
end Ricemath_Frame.Model;
