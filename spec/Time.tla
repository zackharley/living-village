---- MODULE Time ----
EXTENDS Naturals, FiniteSets, Sequences
VARIABLES t, prev, pending, cancelled, ran
vars == <<t, prev, pending, cancelled, ran>>
Init == t = 0 /\ prev = 0 /\ pending = {1,2,3} /\ cancelled = {} /\ ran = {}
Advance ==
    \/ 1 \in pending /\ (\A j \in pending : 1 <= j) /\ t' = 1 /\ prev' = t /\ pending' = pending \ {1} /\ cancelled' = cancelled /\ ran' = ran \cup {1}
    \/ 2 \in pending /\ (\A j \in pending : 2 <= j) /\ t' = 2 /\ prev' = t /\ pending' = pending \ {2} /\ cancelled' = cancelled /\ ran' = ran \cup {2}
    \/ 3 \in pending /\ (\A j \in pending : 3 <= j) /\ t' = 3 /\ prev' = t /\ pending' = pending \ {3} /\ cancelled' = cancelled /\ ran' = ran \cup {3}
    \/ 1 \in pending /\ t' = t /\ prev' = prev /\ pending' = pending \ {1} /\ cancelled' = cancelled \cup {1} /\ ran' = ran
    \/ 2 \in pending /\ t' = t /\ prev' = prev /\ pending' = pending \ {2} /\ cancelled' = cancelled \cup {2} /\ ran' = ran
    \/ 3 \in pending /\ t' = t /\ prev' = prev /\ pending' = pending \ {3} /\ cancelled' = cancelled \cup {3} /\ ran' = ran
Done == pending = {}
Next == Advance \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Advance)
Safe == prev <= t /\ ran \cap cancelled = {} /\ ran \cup pending \cup cancelled = 1..3
Progress == <>Done
====
