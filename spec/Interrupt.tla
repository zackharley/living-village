---- MODULE Interrupt ----
EXTENDS Naturals
VARIABLES stage, tickets, urgent
vars == <<stage,tickets,urgent>>
Init == /\ stage=0 /\ tickets=1 /\ urgent=FALSE
Pop == /\ stage=0 /\ stage'=1 /\ tickets'=0 /\ UNCHANGED urgent
Action == /\ stage=1 /\ stage'=2 /\ urgent' \in BOOLEAN
          /\ tickets'=(IF urgent' THEN 1 ELSE 0)
Finish == /\ stage=2 /\ stage'=3 /\ UNCHANGED urgent
          /\ tickets'=tickets+(IF urgent THEN 0 ELSE 1)
Done == stage=3
Next == Pop \/ Action \/ Finish \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Next)
Safe == tickets<=1 /\ (Done => tickets=1)
Progress == <>Done
====
