---- MODULE Walk ----
EXTENDS Naturals
VARIABLES site, destination, remaining, now, due
vars == <<site, destination, remaining, now, due>>
Init == /\ site = "shop" /\ destination = "none"
        /\ remaining = 0 /\ now = 0 /\ due = 0
Depart == /\ due = 0 /\ destination' = "market"
          /\ remaining' \in 1..3 /\ due' = now + remaining'
          /\ UNCHANGED <<now,site>>
Tick == /\ remaining > 0 /\ now' = now + 1
        /\ remaining' = remaining - 1
        /\ site' = IF remaining = 1 THEN destination ELSE site
        /\ destination' = IF remaining = 1 THEN "none" ELSE destination
        /\ UNCHANGED due
Done == site = "market"
Next == Depart \/ Tick \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Next)
Local(s) == site = s /\ destination = "none"
Safe == /\ (remaining > 0 => ~Local("shop") /\ ~Local("market"))
        /\ (remaining = 0 <=> destination = "none")
        /\ now + remaining = due
        /\ (Done => now = due /\ Local("market"))
Progress == <>Done
====
