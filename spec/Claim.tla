---- MODULE Claim ----
EXTENDS Naturals
VARIABLES local, clue, denied, stock, received, age
v == <<local,clue,denied,stock,received,age>>
Init == /\ local \in BOOLEAN /\ clue \in BOOLEAN /\ denied = FALSE
        /\ stock = 1 /\ received = 0 /\ age = 0
Ask == /\ local /\ clue /\ age < 2 /\ denied'=TRUE
       /\ UNCHANGED <<local,clue,stock,received,age>>
Take == /\ local /\ denied /\ clue /\ stock>0 /\ age<2
        /\ stock'=0 /\ received'=1 /\ UNCHANGED <<local,clue,age,denied>>
Tick == /\ age<2 /\ age'=age+1 /\ UNCHANGED <<local,clue,denied,stock,received>>
Next == Ask \/ Take \/ Tick \/ UNCHANGED v
Spec == Init /\ [][Next]_v
Safe == /\ stock+received=1 /\ (received=1 => local /\ clue /\ denied)
====
