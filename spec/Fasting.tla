---- MODULE Fasting ----
EXTENDS Naturals
VARIABLES hp, fast
v == <<hp,fast>>
Init == hp=2 /\ fast=0
Next == \/ /\ hp>0 /\ fast'=0 /\ hp'=hp
        \/ /\ hp>0 /\ fast'=fast+1 /\ hp'=IF fast>=1 THEN hp-1 ELSE hp
        \/ UNCHANGED v
Spec == Init /\ [][Next]_v
Safe == hp \in 0..2 /\ fast \in 0..3
====
