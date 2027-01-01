---- MODULE Tenancy ----
EXTENDS Naturals, FiniteSets
VARIABLES refused, labour, phase, staff, hidden, belief, trip
vars == <<refused,labour,phase,staff,hidden,belief,trip>>
Init == refused=FALSE /\ labour=FALSE /\ phase="empty" /\ staff={} /\ hidden=FALSE /\ belief=FALSE /\ trip=FALSE
Change == hidden'= ~hidden /\ UNCHANGED <<phase,staff,belief,trip>>
Read == belief'=hidden /\ trip'=hidden /\ UNCHANGED <<phase,staff,hidden>>
Convert == phase="empty" /\ phase'="building" /\ UNCHANGED <<staff,hidden,belief,trip>>
Open == phase="building" /\ phase'="open" /\ UNCHANGED <<staff,hidden,belief,trip>>
Hire == phase="open" /\ trip /\ hidden /\ Cardinality(staff)<2 /\ (\E i \in 1..3: staff'=staff \cup {i}) /\ UNCHANGED <<phase,hidden,belief,trip>>
Close == phase="open" /\ phase'="empty" /\ staff'={} /\ UNCHANGED <<hidden,belief,trip>>
Reject == trip /\ ~hidden /\ refused'=TRUE /\ UNCHANGED <<labour,phase,staff,hidden,belief,trip>>
OddJob == labour'=TRUE /\ UNCHANGED <<refused,phase,staff,hidden,belief,trip>>
Next == Reject \/ OddJob \/ ((Change \/ Read \/ Convert \/ Open \/ Hire \/ Close) /\ UNCHANGED <<refused,labour>>)
Safe == (refused => ENABLED OddJob) /\ trip=belief /\ Cardinality(staff)<=2 /\ (phase#"open" => staff={})
====
