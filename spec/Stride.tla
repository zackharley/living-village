---- MODULE Stride ----
EXTENDS Naturals
VARIABLES x, shut, ticks
vars == <<x,shut,ticks>>
Init == /\ x = 0 /\ ticks = 0 /\ shut \in BOOLEAN
Step == /\ ticks < 5 /\ ticks' = ticks+1 /\ UNCHANGED shut
        /\ x' = IF (x = 1 /\ shut) \/ x = 3 THEN x ELSE x+1
Done == ticks = 5
Next == Step \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Next)
Safe == /\ x <= ticks /\ (shut => x <= 1)
Progress == <>(Done /\ (shut \/ x = 3))
====
