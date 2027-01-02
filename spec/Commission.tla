---- MODULE Commission ----
EXTENDS Naturals
VARIABLES buyer, market, worker, outside, phase
vars == <<buyer,market,worker,outside,phase>>
Init == buyer=6 /\ market=0 /\ worker=0 /\ outside=0 /\ phase="idle"
Order == phase="idle" /\ buyer>=6 /\ phase'="open" /\ buyer'=buyer-4
         /\ market'=market+4 /\ UNCHANGED <<worker,outside>>
Accept == phase="open" /\ phase'="busy" /\ UNCHANGED <<buyer,market,worker,outside>>
Refund == phase \in {"open","busy"} /\ phase'="closed" /\ buyer'=buyer+market
          /\ market'=0 /\ UNCHANGED <<worker,outside>>
Finish == phase="busy" /\ phase'="closed" /\ worker'=worker+3 /\ outside'=outside+1
          /\ market'=market-4 /\ UNCHANGED buyer
Next == Order \/ Accept \/ Refund \/ Finish \/ UNCHANGED vars
Safe == buyer+market+worker+outside=6 /\ buyer>=2 /\ market>=0
        /\ (phase \in {"open","busy"} <=> market=4)
        /\ (worker>0 => phase="closed" /\ buyer=2)
====
