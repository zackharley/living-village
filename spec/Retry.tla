---- MODULE Retry ----
EXTENDS Naturals
VARIABLES failures, plan, paid
vars == <<failures,plan,paid>>
Init == /\ failures=0 /\ plan="work" /\ paid=0
Busy == /\ plan="work" /\ failures'=failures+1
        /\ plan'=(IF failures'=3 THEN "reconsider" ELSE "work") /\ UNCHANGED paid
Review == /\ plan="reconsider" /\ plan' \in {"ask","pause"} /\ UNCHANGED <<failures, paid>>
Apply == /\ plan="ask" /\ paid' \in 0..1 /\ plan'="pause" /\ UNCHANGED failures
Next == Busy \/ Review \/ Apply \/ (plan="pause" /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Next)
Safe == failures<=3 /\ (paid=1 => plan="pause")
Progress == <>(plan="pause")
====
