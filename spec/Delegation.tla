---- MODULE Delegation ----
EXTENDS Naturals
VARIABLES seen, fresh, together, request, accepted, delivered, away, verified, burials
vars == <<seen,fresh,together,request,accepted,delivered,away,verified,burials>>
Init == /\ seen = FALSE /\ fresh = FALSE /\ together = FALSE /\ request = FALSE
        /\ accepted = FALSE /\ delivered = FALSE /\ away = FALSE
        /\ verified = FALSE /\ burials = 0
Next == \/ /\ seen' = TRUE /\ UNCHANGED <<fresh,together,request,accepted,delivered,away,verified,burials>>
        \/ /\ together' = ~together /\ UNCHANGED <<seen,fresh,request,accepted,delivered,away,verified,burials>>
        \/ /\ seen /\ fresh' = ~fresh /\ UNCHANGED <<seen,together,request,accepted,delivered,away,verified,burials>>
        \/ /\ seen /\ fresh /\ together /\ ~request /\ request' = TRUE /\ accepted' \in BOOLEAN
           /\ UNCHANGED <<seen,fresh,together,delivered,away,verified,burials>>
        \/ /\ accepted /\ ~delivered /\ delivered' = TRUE
           /\ UNCHANGED <<seen,fresh,together,request,accepted,away,verified,burials>>
        \/ /\ delivered /\ away' = TRUE /\ UNCHANGED <<seen,fresh,together,request,accepted,delivered,verified,burials>>
        \/ /\ away /\ verified' = TRUE /\ UNCHANGED <<seen,fresh,together,request,accepted,delivered,away,burials>>
        \/ /\ delivered /\ burials = 0 /\ burials' = burials + 1
           /\ UNCHANGED <<seen,fresh,together,request,accepted,delivered,away,verified>>
Spec == Init /\ [][Next]_vars
Safe == (accepted => request /\ seen) /\ (delivered => accepted) /\ (verified => away /\ delivered) /\ (burials > 0 => delivered) /\ burials <= 1
Local == [][request' # request => (together /\ fresh)]_vars
====
