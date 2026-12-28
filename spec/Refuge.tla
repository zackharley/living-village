---- MODULE Refuge ----
EXTENDS Naturals
VARIABLES unsafe, offer, wage, workplace
vars == <<unsafe,offer,wage,workplace>>
Init == /\ unsafe \in BOOLEAN /\ offer \in BOOLEAN /\ wage=0 /\ workplace="closed"
Choose == /\ workplace="closed"
          /\ workplace'="reviewed"
          /\ wage'=(IF ~unsafe /\ offer THEN 1 ELSE 0)
          /\ UNCHANGED <<unsafe,offer>>
Next == Choose \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars
Safe == wage=1 => (~unsafe /\ offer /\ workplace="reviewed")
====
