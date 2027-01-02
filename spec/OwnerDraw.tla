---- MODULE OwnerDraw ----
EXTENDS Naturals
VARIABLES firm, earned, due, owner, paid, worker, closed
vars == <<firm,earned,due,owner,paid,worker,closed>>
Init == firm=6 /\ earned=3 /\ due=2 /\ owner=0 /\ worker=0 /\ paid=0 /\ closed=FALSE
Pay == ~closed /\ due>0 /\ firm>0 /\ firm'=firm-1 /\ due'=due-1
       /\ worker'=worker+1 /\ UNCHANGED <<owner,paid,closed,earned>>
Draw == ~closed /\ earned>paid /\ firm>due+2 /\ firm'=firm-1
        /\ owner'=owner+1 /\ paid'=paid+1 /\ UNCHANGED <<due,earned,worker,closed>>
Close == ~closed /\ due=0 /\ closed'=TRUE /\ owner'=owner+firm /\ firm'=0
         /\ UNCHANGED <<due,earned,worker,paid>>
Next == Draw \/ Pay \/ Close \/ UNCHANGED vars
Safe == firm+owner+worker=6 /\ worker+due=2 /\ paid<=earned
        /\ (closed => due=0 /\ firm=0) /\ (~closed => firm>=due+2)
====
