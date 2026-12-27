---- MODULE Ownership ----
EXTENDS Naturals, FiniteSets, Sequences
VARIABLES title, holder, cash, closed
vars == <<title, holder, cash, closed>>
Init == title = {1} /\ holder = 1 /\ cash = 0 /\ closed = FALSE
Advance ==
    \/ ~closed /\ title' = {2} /\ holder' = 2 /\ cash' = 1 /\ closed' = TRUE
    \/ ~closed /\ title' = title /\ holder' = 2 /\ cash' = cash /\ closed' = TRUE
    \/ ~closed /\ title' = title /\ holder' = holder /\ cash' = cash /\ closed' = TRUE
Done == closed
Next == Advance \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Advance)
Safe == Cardinality(title) = 1 /\ (title = {2} <=> cash = 1) /\ holder \in 1..2
Progress == <>Done
====
