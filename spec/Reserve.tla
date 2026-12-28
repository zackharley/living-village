---- MODULE Reserve ----
EXTENDS Naturals
VARIABLES purse, stall, bag
vars == <<purse,stall,bag>>
Init == /\ purse \in 0..8 /\ stall \in 0..3 /\ bag=0
Price == IF stall < 2 THEN 3 ELSE 1
Buy == /\ bag=0 /\ stall>0 /\ purse>=2*Price
       /\ bag'=1 /\ stall'=stall-1 /\ purse'=purse-Price
Next == Buy \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars
Safe == /\ bag<=1 /\ (bag=1 => purse>=1)
====
