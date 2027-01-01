---- MODULE Tenancy ----
EXTENDS Naturals, FiniteSets
VARIABLES phase, staff, hidden, belief, trip
vars == <<phase,staff,hidden,belief,trip>>
Init == phase="empty" /\ staff={} /\ hidden=FALSE /\ belief=FALSE /\ trip=FALSE
Change == hidden'= ~hidden /\ UNCHANGED <<phase,staff,belief,trip>>
Read == belief'=hidden /\ trip'=hidden /\ UNCHANGED <<phase,staff,hidden>>
Convert == phase="empty" /\ phase'="building" /\ UNCHANGED <<staff,hidden,belief,trip>>
Open == phase="building" /\ phase'="open" /\ UNCHANGED <<staff,hidden,belief,trip>>
Hire == phase="open" /\ trip /\ hidden /\ Cardinality(staff)<2 /\ (\E i \in 1..3: staff'=staff \cup {i}) /\ UNCHANGED <<phase,hidden,belief,trip>>
Close == phase="open" /\ phase'="empty" /\ staff'={} /\ UNCHANGED <<hidden,belief,trip>>
Next == Change \/ Read \/ Convert \/ Open \/ Hire \/ Close
Safe == trip=belief /\ Cardinality(staff)<=2 /\ (phase#"open" => staff={})
====
