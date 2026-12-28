---- MODULE Reach ----
EXTENDS Naturals
VARIABLES phase, near, free, paid, held
vars == <<phase,near,free,paid,held>>
Init == /\ phase = 0 /\ near = TRUE /\ free = TRUE /\ paid = FALSE /\ held = FALSE
Approach == /\ phase = 0 /\ phase' = 1
            /\ near' \in BOOLEAN /\ free' \in BOOLEAN
            /\ UNCHANGED <<paid,held>>
Commit == /\ phase = 1 /\ phase' = 2
          /\ UNCHANGED <<near,free>>
          /\ ((paid' = near /\ held' = FALSE) \/ (held' = free /\ paid' = FALSE))
Next == Approach \/ Commit \/ (phase = 2 /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Next)
Safe == /\ (paid => near /\ phase = 2)
        /\ (held => free /\ phase = 2)
        /\ ~(held /\ paid)
Progress == <>(phase = 2)
====
