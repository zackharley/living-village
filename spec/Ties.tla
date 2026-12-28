---- MODULE Ties ----
EXTENDS Naturals, FiniteSets
VARIABLES ties
Init == ties = {1,2}
Next == \/ \E i \in {2,3,4} \ ties : ties' = (ties \ (ties \ {1})) \cup {i}
        \/ UNCHANGED ties
Spec == Init /\ [][Next]_ties
Safe == 1 \in ties /\ Cardinality(ties)=2
====
