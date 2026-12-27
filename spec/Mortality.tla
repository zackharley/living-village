---- MODULE Mortality ----
EXTENDS Naturals, FiniteSets, Sequences
VARIABLES alive, pending, invalid, acted
vars == <<alive, pending, invalid, acted>>
Init == alive = TRUE /\ pending = TRUE /\ invalid = FALSE /\ acted = FALSE
Advance ==
    \/ alive /\ alive' = FALSE /\ pending' = FALSE /\ invalid' = pending /\ acted' = acted
    \/ pending /\ alive /\ alive' = alive /\ pending' = FALSE /\ invalid' = invalid /\ acted' = TRUE
Done == ~alive /\ ~pending
Next == Advance \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Advance)
Safe == ~(invalid /\ acted)
Progress == <>Done
====
