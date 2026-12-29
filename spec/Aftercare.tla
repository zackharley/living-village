---- MODULE Aftercare ----
EXTENDS Naturals
VARIABLES seen, removed, dirty, buried, heir
vars == <<seen, removed, dirty, buried, heir>>
Init == /\ seen = FALSE /\ removed = FALSE /\ dirty \in BOOLEAN
        /\ buried = FALSE /\ heir = 0
Next == \/ /\ seen' = TRUE /\ UNCHANGED <<removed,dirty,buried,heir>>
        \/ /\ seen /\ heir = 0 /\ heir' \in {1,2}
           /\ UNCHANGED <<seen,removed,dirty,buried>>
        \/ /\ seen /\ removed' = TRUE /\ UNCHANGED <<seen,dirty,buried,heir>>
        \/ /\ removed /\ dirty' = FALSE /\ UNCHANGED <<seen,removed,buried,heir>>
        \/ /\ removed /\ buried' = TRUE /\ UNCHANGED <<seen,removed,dirty,heir>>
Spec == Init /\ [][Next]_vars
Safe == (buried => removed) /\ (removed => seen) /\ (heir # 0 => seen)
Unique == [][heir # 0 => heir' = heir]_vars
====
