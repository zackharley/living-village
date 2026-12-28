---- MODULE Workshop ----
EXTENDS Naturals
VARIABLES shut, stage, trace, route
vars == <<shut,stage,trace,route>>
Init == /\ shut \in BOOLEAN /\ stage = 0 /\ trace = "none" /\ route = "none"
Incident == /\ stage = 0 /\ stage' = 1 /\ UNCHANGED <<shut,route>>
            /\ trace' = IF shut THEN "noise" ELSE "sight"
Leave == /\ stage = 1 /\ stage' = 2 /\ UNCHANGED <<shut,trace>>
         /\ route' = IF shut THEN "yard" ELSE "passage"
Arrive == /\ stage = 2 /\ stage' = 3 /\ UNCHANGED <<shut,trace,route>>
Done == stage = 3
Next == Incident \/ Leave \/ Arrive \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Next)
Safe == /\ (shut => (trace # "sight" /\ route # "passage"))
        /\ (stage >= 2 => route # "none")
        /\ (stage > 0 => trace # "none")
Progress == <>Done
====
