---- MODULE Task ----
EXTENDS Naturals
VARIABLES stage, paid, interrupted
vars == <<stage,paid,interrupted>>
Init == /\ stage = 0 /\ paid = 0 /\ interrupted = FALSE
Prepare == /\ stage = 0 /\ stage' = 1 /\ UNCHANGED <<paid,interrupted>>
Cancel == /\ stage = 1 /\ stage' = 3 /\ interrupted' = TRUE /\ UNCHANGED paid
Work == /\ stage = 1 /\ stage' = 2 /\ paid' = paid+1 /\ UNCHANGED interrupted
BreakTime == /\ stage = 2 /\ stage' = 3 /\ UNCHANGED <<paid,interrupted>>
Done == stage = 3
Next == Prepare \/ Cancel \/ Work \/ BreakTime \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Next)
Safe == paid <= 1 /\ (interrupted => paid = 0)
Progress == <>Done
====
