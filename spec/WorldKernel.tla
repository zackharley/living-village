---- MODULE WorldKernel ----
EXTENDS Naturals, FiniteSets, Sequences
VARIABLES t, log, value
vars == <<t, log, value>>
Init == t = 0 /\ log = <<>> /\ value = 0
Advance ==
    \/ t < 4 /\ t' = t+1 /\ log' = Append(log,TRUE) /\ value' = value+1
    \/ t < 4 /\ t' = t+1 /\ log' = Append(log,FALSE) /\ value' = value
Done == t = 4
Next == Advance \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Advance)
Safe == Len(log) = t /\ value = Cardinality({i \in 1..t : log[i]})
Progress == <>Done
====
