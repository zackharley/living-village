---- MODULE Location ----
EXTENDS Naturals, FiniteSets, Sequences
VARIABLES place, steps
vars == <<place, steps>>
Init == place = {1} /\ steps = 0
Advance ==
    \/ steps < 4 /\ 1 \in place /\ place' = {2} /\ steps' = steps+1
    \/ steps < 4 /\ 2 \in place /\ place' = {1} /\ steps' = steps+1
    \/ steps < 4 /\ 2 \in place /\ place' = {3} /\ steps' = steps+1
    \/ steps < 4 /\ 3 \in place /\ place' = {2} /\ steps' = steps+1
Done == steps = 4
Next == Advance \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Advance)
Safe == Cardinality(place) = 1 /\ place \subseteq 1..3
Progress == <>Done
====
