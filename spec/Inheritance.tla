---- MODULE Inheritance ----
EXTENDS Naturals, FiniteSets, Sequences
VARIABLES dead, owner, awards
vars == <<dead, owner, awards>>
Init == dead = FALSE /\ owner = 1 /\ awards = <<>>
Advance ==
    \/ ~dead /\ dead' = TRUE /\ owner' = owner /\ awards' = awards
    \/ dead /\ owner = 1 /\ dead' = dead /\ owner' = 2 /\ awards' = Append(awards,2)
    \/ dead /\ owner = 1 /\ dead' = dead /\ owner' = 3 /\ awards' = Append(awards,3)
Done == owner # 1
Next == Advance \/ (Done /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Advance)
Safe == Len(awards) <= 1 /\ (owner # 1 => dead /\ awards = <<owner>>)
Progress == <>Done
====
