---- MODULE ActionResolution ----
EXTENDS Naturals, FiniteSets, Sequences
VARIABLES queue, wins, stock
vars == <<queue, wins, stock>>
Init == queue = {1,2} /\ wins = {} /\ stock = 1
Advance ==
    \/ 1 \in queue /\ (\A j \in queue : 1 <= j) /\ queue' = queue \ {1} /\ wins' = (IF stock = 1 THEN wins \cup {1} ELSE wins) /\ stock' = 0
    \/ 2 \in queue /\ (\A j \in queue : 2 <= j) /\ queue' = queue \ {2} /\ wins' = (IF stock = 1 THEN wins \cup {2} ELSE wins) /\ stock' = 0
Done == queue = {}
Next == Advance \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Advance)
Safe == Cardinality(wins) + stock = 1 /\ wins \subseteq {1}
Progress == <>Done
====
