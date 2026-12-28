---- MODULE Recovery ----
EXTENDS Naturals
VARIABLES phase, here, held, tries
vars == <<phase,here,held,tries>>
Init == /\ phase = "search" /\ here \in BOOLEAN /\ held = FALSE /\ tries = 0
Search == /\ phase = "search" /\ phase' = "check" /\ tries' = tries+1
          /\ UNCHANGED <<here,held>>
Move == /\ phase = "check" /\ here /\ here' = FALSE /\ UNCHANGED <<phase,held,tries>>
Check == /\ phase = "check" /\ held' = here
         /\ phase' = IF here THEN "return" ELSE IF tries < 2 THEN "search" ELSE "stop"
         /\ UNCHANGED <<here,tries>>
Return == /\ phase = "return" /\ phase' = "stop" /\ UNCHANGED <<held,here,tries>>
Cancel == /\ phase # "stop" /\ phase' = "stop" /\ UNCHANGED <<held,here,tries>>
Next == Search \/ Move \/ Check \/ Return \/ Cancel \/ (phase="stop" /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars /\ WF_vars(Next)
Safe == /\ tries <= 2 /\ (held => here) /\ (phase = "return" => held)
Progress == <>(phase="stop")
====
