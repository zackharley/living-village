---- MODULE Situation ----
EXTENDS Naturals
VARIABLES hazard, aware, shock, threat, action, phase
vars == <<hazard, aware, shock, threat, action, phase>>
Init == /\ hazard \in BOOLEAN /\ threat \in BOOLEAN
        /\ aware = FALSE /\ shock = FALSE /\ action = "work" /\ phase = 0
Perceive == /\ phase = 0 /\ aware' \in (IF hazard THEN BOOLEAN ELSE {FALSE})
            /\ shock' = (aware' \/ threat)
            /\ action' = (IF shock' THEN "interrupt" ELSE action)
            /\ phase' = 1 /\ UNCHANGED <<hazard, threat>>
Choose == /\ phase = 1
          /\ action' \in (IF shock \/ threat \/ aware THEN {"freeze","leave","help"}
                           ELSE {"work"})
          /\ phase' = 2 /\ UNCHANGED <<hazard, aware, threat, shock>>
Clear == /\ phase = 2 /\ phase' = 3 /\ hazard' = FALSE /\ threat' = FALSE
         /\ aware' = FALSE /\ UNCHANGED <<action, shock>>
Recover == /\ phase = 3 /\ phase' = 4 /\ shock' = FALSE
           /\ UNCHANGED <<hazard, aware, threat, action>>
Advance == Perceive \/ Choose \/ Clear \/ Recover
Next == Advance \/ (phase = 4 /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Advance)
Safe == /\ (aware => hazard)
        /\ (phase > 0 /\ (shock \/ aware \/ threat) => action # "work")
        /\ (phase = 1 /\ shock => action = "interrupt")
        /\ (phase = 2 /\ ~aware /\ ~threat => action = "work")
        /\ (phase = 3 /\ action # "work" => shock)
Progress == <>(phase = 4)
====
