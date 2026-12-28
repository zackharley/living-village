---- MODULE Pulse ----
EXTENDS Naturals
VARIABLES sent, credit, elapsed, committed
vars == <<sent,credit,elapsed,committed>>
Init == /\ sent = 0 /\ credit = 0 /\ elapsed = 0 /\ committed = 0
Frame == /\ elapsed < 8 /\ elapsed' = elapsed + 1
         /\ credit' = credit + 1 /\ UNCHANGED <<sent,committed>>
Send == /\ sent = 0 /\ credit > 0 /\ sent' = credit
        /\ credit' = 0 /\ UNCHANGED <<elapsed,committed>>
Receive == /\ sent > 0 /\ committed' = committed + sent
           /\ sent' = 0 /\ UNCHANGED <<elapsed,credit>>
Done == committed = 8
Next == Frame \/ Send \/ Receive \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Send) /\ WF_vars(Receive) /\ WF_vars(Frame)
Safe == committed + sent + credit = elapsed
Progress == <>Done
====
