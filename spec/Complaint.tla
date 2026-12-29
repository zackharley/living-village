---- MODULE Complaint ----
EXTENDS Naturals, FiniteSets
VARIABLES saw, heard, filed
v == <<saw,heard,filed>>
Init == /\ saw \in SUBSET {1,2,3} /\ heard={} /\ filed={}
Tell == /\ saw # {} /\ heard' \in SUBSET {1,2,3} /\ UNCHANGED <<saw,filed>>
File == /\ \E i \in saw: filed'=filed \cup {i}
        /\ UNCHANGED <<saw,heard>>
Next == Tell \/ File \/ UNCHANGED v
Spec == Init /\ [][Next]_v
Safe == /\ filed \subseteq saw /\ (Cardinality(filed)>=2 => Cardinality(saw)>=2)
====
