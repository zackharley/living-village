---- MODULE Steward ----
EXTENDS Naturals
VARIABLES owner, holder, purse, fund, evidence, paid, stock, meals
v == <<owner,holder,purse,fund,evidence,paid,stock,meals>>
Init == /\ owner=1 /\ holder=1 /\ purse=2 /\ fund=0 /\ evidence=0 /\ paid=0 /\ stock=2 /\ meals=0
Loan == /\ holder=owner /\ holder'=2 /\ UNCHANGED <<owner,purse,fund,evidence,paid,stock,meals>>
Return == /\ holder=2 /\ holder'=owner /\ UNCHANGED <<owner,purse,fund,evidence,paid,stock,meals>>
Tax == /\ purse>0 /\ purse'=purse-1 /\ fund'=fund+1 /\ UNCHANGED <<owner,holder,evidence,paid,stock,meals>>
Hear == /\ evidence<2 /\ evidence'=evidence+1 /\ UNCHANGED <<owner,holder,purse,fund,paid,stock,meals>>
Order == /\ evidence=2 /\ paid=0 /\ purse>0 /\ purse'=purse-1 /\ paid'=1 /\ UNCHANGED <<owner,holder,fund,evidence,stock,meals>>
Eat == /\ stock>0 /\ stock'=stock-1 /\ meals'=meals+1 /\ UNCHANGED <<owner,holder,purse,fund,evidence,paid>>
Next == Loan \/ Return \/ Tax \/ Hear \/ Order \/ Eat \/ UNCHANGED v
Spec == Init /\ [][Next]_v
Safe == /\ owner=1 /\ holder \in {1,2} /\ purse+fund+paid=2 /\ (paid=1 => evidence=2) /\ stock+meals=2 /\ stock>=0 /\ purse>=0
====
