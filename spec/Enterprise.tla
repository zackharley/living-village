---- MODULE Enterprise ----
EXTENDS Naturals
VARIABLES purse, till, held, closed
vars == <<purse,till,held,closed>>
Init == purse = 2 /\ till = 2 /\ held = 0 /\ closed = FALSE
Reserve == ~closed /\ held < till /\ held' = held + 1 /\ UNCHANGED <<purse,till,closed>>
Pay == held > 0 /\ till' = till - 1 /\ purse' = purse + 1 /\ held' = held - 1 /\ UNCHANGED closed
Buy == ~closed /\ held < till /\ till' = till - 1 /\ purse' = purse + 1 /\ UNCHANGED <<held,closed>>
Close == till = 0 /\ closed' = TRUE /\ UNCHANGED <<purse,till,held>>
Fund == purse > 0 /\ purse' = purse - 1 /\ till' = till + 1 /\ closed' = FALSE /\ UNCHANGED held
Next == Reserve \/ Pay \/ Buy \/ Close \/ Fund
Safe == till + purse = 4 /\ held <= till /\ (closed => held = 0)
====
