---- MODULE Settlement ----
EXTENDS Naturals
VARIABLES purse, till, stock, bag, due, paid
vars == <<purse,till,stock,bag,due,paid>>
Init == purse=2 /\ till=1 /\ stock=2 /\ bag=0 /\ due=3 /\ paid=0
Buy == purse>0 /\ stock>0 /\ purse'=purse-1 /\ till'=till+1
       /\ stock'=stock-1 /\ bag'=bag+1 /\ UNCHANGED <<due,paid>>
Pay == \E n \in 1..3: n<=due /\ n<=till /\ due'=due-n /\ paid'=paid+n
       /\ till'=till-n /\ purse'=purse+n /\ UNCHANGED <<stock,bag>>
Next == Buy \/ Pay \/ UNCHANGED vars
Safe == purse+till=3 /\ stock+bag=2 /\ due+paid=3
        /\ (due=0 => ~ENABLED Pay) /\ (stock=0 => ~ENABLED Buy)
====
