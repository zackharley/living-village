---- MODULE Industry ----
EXTENDS Naturals, FiniteSets
VARIABLES roster, working, day, sources, opened
vars == <<roster,working,day,sources,opened>>
Init == roster={} /\ working={} /\ day=0 /\ sources={} /\ opened=FALSE
Source == ~opened /\ (\E g \in {"wood","flour"}: sources'=sources \cup {g})
          /\ UNCHANGED <<roster,working,day,opened>>
Open == {"wood","flour"} \subseteq sources /\ opened'=TRUE
        /\ UNCHANGED <<roster,working,day,sources>>
Hire == opened /\ Cardinality(roster)<2 /\ (\E i \in 1..3: roster'=roster \cup {i})
        /\ UNCHANGED <<working,day,sources,opened>>
Attend == working' \in SUBSET roster /\ UNCHANGED <<roster,day,sources,opened>>
Tomorrow == day<2 /\ day'=day+1 /\ working'={} /\ UNCHANGED <<roster,sources,opened>>
Next == Source \/ Open \/ Hire \/ Attend \/ Tomorrow
Safe == working \subseteq roster /\ Cardinality(roster)<=2
        /\ (opened => {"wood","flour"} \subseteq sources) /\ (roster#{} => opened)
====
