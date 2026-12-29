---- MODULE Bakery ----
EXTENDS Naturals
VARIABLES till, wages, stock, sold, batches, age, cue, choice
v == <<till,wages,stock,sold,batches,age,cue,choice>>
Init == /\ till = 4 /\ wages = 0 /\ stock = 0 /\ sold = 0
        /\ batches = 0 /\ age = 0 /\ cue = 0 /\ choice = 0
Bake(rate) == /\ stock < 2 /\ till >= rate
              /\ till' = till - rate /\ wages' = wages + rate
              /\ stock' = stock + 2 /\ batches' = batches + 1
              /\ UNCHANGED <<sold,age,cue,choice>>
Sale == /\ stock > 0 /\ sold < 4 /\ stock' = stock - 1
        /\ sold' = sold + 1 /\ till' = till + 1
        /\ UNCHANGED <<wages,batches,age,cue,choice>>
Recall == /\ cue' \in 0..1 /\ age' \in age..4
          /\ choice' = IF age' <= 1 + cue' THEN 1 ELSE 0
          /\ UNCHANGED <<till,wages,stock,sold,batches>>
Spec == Init /\ [][(\E r \in 1..3 : Bake(r)) \/ Sale \/ Recall]_v
Safe == /\ till \in Nat /\ till + wages = 4 + sold
        /\ stock + sold = 2 * batches /\ stock \in Nat
        /\ (choice = 1 => age <= 1 + cue)
====
