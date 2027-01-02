---- MODULE Carry ----
EXTENDS Naturals
VARIABLES stock, offered, sold, quota, day
vars == <<stock,offered,sold,quota,day>>
Init == stock=4 /\ offered=3 /\ sold=0 /\ quota=1 /\ day=0
Sell == quota>0 /\ offered>0 /\ stock>0 /\ sold'=sold+1
        /\ quota'=quota-1 /\ stock'=stock-1 /\ offered'=offered-1 /\ UNCHANGED day
Renew == day<3 /\ quota=0 /\ day'=day+1 /\ quota'=1 /\ UNCHANGED <<stock,offered,sold>>
Next == Sell \/ Renew \/ UNCHANGED vars
Safe == stock=offered+1 /\ sold+offered=3 /\ sold<=day+1 /\ ((quota>0 /\ offered>0) => ENABLED Sell)
====
