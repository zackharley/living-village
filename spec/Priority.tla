---- MODULE Priority ----
EXTENDS Naturals
VARIABLES danger, hungry, ready, action
vars == <<danger,hungry,ready,action>>
Init == /\ danger \in BOOLEAN /\ hungry \in BOOLEAN /\ ready \in BOOLEAN
        /\ action = "prepare"
Decide == /\ action = "prepare"
          /\ action' = IF danger THEN "escape"
                       ELSE IF hungry /\ ready THEN "meal"
                       ELSE IF hungry THEN "seek" ELSE "routine"
          /\ UNCHANGED <<danger,hungry,ready>>
Done == action # "prepare"
Next == Decide \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Decide)
Safe == Done => /\ (danger => action = "escape")
                /\ (~danger /\ hungry /\ ready => action = "meal")
                /\ (hungry => action # "routine")
Progress == <>Done
====
