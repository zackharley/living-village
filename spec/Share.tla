---- MODULE Share ----
EXTENDS Naturals
VARIABLES nearby, willing, donor, receiver
vars == <<nearby,willing,donor,receiver>>
Init == /\ nearby \in BOOLEAN /\ willing \in BOOLEAN /\ donor=1 /\ receiver=0
Give == /\ nearby /\ willing /\ donor>0 /\ receiver=0
        /\ donor'=donor-1 /\ receiver'=receiver+1 /\ UNCHANGED <<nearby,willing>>
Next == Give \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars
Safe == /\ donor+receiver=1 /\ donor \in 0..1 /\ (receiver=1 => nearby /\ willing)
====
