---- MODULE Market ----
EXTENDS Naturals, FiniteSets
VARIABLES pending, kit, job, owed, paid
vars == <<pending, kit, job, owed, paid>>
Workers == {1,2}
Init == /\ pending = Workers /\ kit = 0 /\ job = 0 /\ owed = 0 /\ paid = 0
Apply(i) == /\ i \in pending /\ pending' = pending \ {i}
            /\ IF kit = 0 THEN /\ kit' = i /\ owed' = i /\ UNCHANGED job
               ELSE /\ job' = i /\ UNCHANGED <<kit,owed>>
            /\ UNCHANGED paid
Settle == /\ owed # 0 /\ paid' = owed /\ owed' = 0
          /\ UNCHANGED <<pending,kit,job>>
Next == (\E i \in Workers: Apply(i)) \/ Settle \/ (pending={} /\ owed=0 /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Next)
Safe == /\ (kit = 0 \/ kit # job)
        /\ Workers \ pending = {kit,job} \ {0}
        /\ (owed = 0 \/ paid = 0) /\ owed + paid = kit
Progress == <>(pending={} /\ paid # 0)
====
