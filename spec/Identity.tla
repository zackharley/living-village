---- MODULE Identity ----
EXTENDS Naturals, FiniteSets, Sequences
VARIABLES ids, live
vars == <<ids, live>>
Init == ids = <<>> /\ live = {}
Advance ==
    \/ Len(ids) < 3 /\ ids' = Append(ids,Len(ids)+1) /\ live' = live \cup {Len(ids)+1}
    \/ live # {} /\ ids' = ids /\ live' = live \ {CHOOSE i \in live : TRUE}
Done == Len(ids) = 3 /\ live = {}
Next == Advance \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Advance)
Safe == Cardinality({ids[i] : i \in 1..Len(ids)}) = Len(ids) /\ live \subseteq 1..Len(ids)
Progress == <>Done
====
