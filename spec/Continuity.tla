---- MODULE Continuity ----
EXTENDS Naturals
VARIABLES clock, history, input, lessons
vars == <<clock,history,input,lessons>>
Init == clock=0 /\ history=0 /\ input=FALSE /\ lessons=0
Tick == clock<4 /\ clock'=clock+1 /\ history'=history+1
        /\ lessons'=lessons+1 /\ UNCHANGED input
Join == ~input /\ input'=TRUE /\ UNCHANGED <<history,clock,lessons>>
Next == Tick \/ Join \/ UNCHANGED vars
Safe == history=clock /\ lessons=history
====
