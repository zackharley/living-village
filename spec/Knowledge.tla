---- MODULE Knowledge ----
EXTENDS Naturals, FiniteSets, Sequences
VARIABLES hidden, observed, heard, source, decision
vars == <<hidden, observed, heard, source, decision>>
Init == hidden = 0 /\ observed = FALSE /\ heard = FALSE /\ source = 0 /\ decision = 0
Advance ==
    \/ hidden = 0 /\ hidden' = 1 /\ observed' = observed /\ heard' = heard /\ source' = source /\ decision' = decision
    \/ hidden = 0 /\ hidden' = 2 /\ observed' = observed /\ heard' = heard /\ source' = source /\ decision' = decision
    \/ hidden # 0 /\ ~observed /\ decision = 0 /\ hidden' = hidden /\ observed' = TRUE /\ heard' = heard /\ source' = source /\ decision' = decision
    \/ observed /\ ~heard /\ decision = 0 /\ hidden' = hidden /\ observed' = observed /\ heard' = TRUE /\ source' = 1 /\ decision' = decision
    \/ hidden # 0 /\ decision = 0 /\ hidden' = hidden /\ observed' = observed /\ heard' = heard /\ source' = source /\ decision' = IF heard THEN 1 ELSE 2
Done == decision # 0
Next == Advance \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Advance)
Safe == (heard => observed /\ source = 1) /\ (decision = 1 => heard) /\ (decision = 2 => ~heard)
Progress == <>Done
====
