---- MODULE Plane ----
EXTENDS Naturals
VARIABLES owner, place, alive, open, witness
vars == <<owner, place, alive, open, witness>>
Init == /\ owner = 1 /\ place = "use1" /\ alive = TRUE
        /\ open \in BOOLEAN /\ witness = FALSE
Death == /\ alive /\ alive' = FALSE
         /\ place' = IF place = "use1" THEN "floor" ELSE place
         /\ UNCHANGED <<owner, open, witness>>
Settle == /\ ~alive /\ owner = 1 /\ owner' = 2
          /\ UNCHANGED <<alive, place, open, witness>>
Find == /\ place = "floor" /\ open /\ witness' = TRUE
        /\ UNCHANGED <<alive, place, open, owner>>
Take == /\ place \in {"floor","bench"} /\ open /\ place' = "use2"
        /\ UNCHANGED <<alive, owner, open, witness>>
Return == /\ place \in {"use1","use2"} /\ place' = "bench"
          /\ UNCHANGED <<alive, owner, open, witness>>
Next == Death \/ Settle \/ Find \/ Take \/ Return \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars /\ WF_vars(Settle)
Safe == /\ owner \in {1,2} /\ place \in {"floor","use1","use2","bench"}
        /\ (~alive => place # "use1") /\ (~open => ~witness)
        /\ (alive => owner = 1)
Progress == (~alive ~> (owner = 2))
====
