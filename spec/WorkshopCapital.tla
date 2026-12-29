---- MODULE WorkshopCapital ----
EXTENDS Naturals
VARIABLES wood, uses, built, shifts, holder, repairs
v == <<wood,uses,built,shifts,holder,repairs>>
Init == /\ wood = 6 /\ uses = 0 /\ built = 0 /\ shifts = 0 /\ holder = 0 /\ repairs = 0
Build == /\ wood > 0 /\ built = 0 /\ wood' = wood - 1 /\ built' = 1
         /\ uses' = 2 /\ UNCHANGED <<shifts,holder,repairs>>
Repair == /\ uses = 0 /\ built = 1 /\ wood > 0 /\ holder = 0
          /\ uses' = 2 /\ repairs' = repairs + 1 /\ wood' = wood - 1
          /\ UNCHANGED <<built,holder,shifts>>
Work(i) == /\ i \in {1,2} /\ holder = 0 /\ uses > 0 /\ wood > 0
           /\ holder' = i /\ shifts' = shifts + 1 /\ uses' = uses - 1
           /\ wood' = wood - 1 /\ UNCHANGED <<built,repairs>>
Release == holder' = 0 /\ UNCHANGED <<wood,uses,built,shifts,repairs>>
Spec == Init /\ [][Build \/ Repair \/ (\E i \in 1..3 : Work(i)) \/ Release]_v
Safe == /\ wood + shifts + built + repairs = 6 /\ wood \in Nat
        /\ uses + shifts = 2*(built+repairs) /\ holder \in 0..2 /\ uses \in 0..2
====
