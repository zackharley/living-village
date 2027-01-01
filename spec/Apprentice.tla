---- MODULE Apprentice ----
EXTENDS Naturals, FiniteSets
VARIABLES active, done, cancelled, cash, lesson, stock, sold, next
vars == <<active,done,cancelled,cash,lesson,stock,sold,next>>
Init == active={1,2} /\ done={} /\ cancelled={} /\ cash=2 /\ lesson=FALSE
        /\ stock={1,2} /\ sold={} /\ next=1
Finish(i) == i \in active /\ cash>0 /\ active'=active \ {i}
             /\ done'=done \cup {i} /\ cash'=cash-1
             /\ lesson'=(lesson \/ (i=2 /\ 1 \in done))
             /\ UNCHANGED <<cancelled,stock,sold,next>>
Stop(i) == i \in active /\ active'=active \ {i} /\ cancelled'=cancelled \cup {i}
           /\ UNCHANGED <<done,cash,lesson,stock,sold,next>>
Sale(i) == i \in stock /\ (i=next \/ next \notin stock)
           /\ stock'=stock \ {i} /\ sold'=sold \cup {i} /\ next'=3-i
           /\ UNCHANGED <<active,done,cancelled,cash,lesson>>
Next == (\E i \in 1..2: Finish(i) \/ Stop(i) \/ Sale(i)) \/ UNCHANGED vars
Safe == cash+Cardinality(done)=2 /\ cash>=Cardinality(active)
        /\ done \cap cancelled={} /\ (lesson => done={1,2})
        /\ Cardinality(stock)+Cardinality(sold)=2 /\ stock \cap sold={}
====
