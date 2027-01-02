---- MODULE Household ----
EXTENDS Naturals
VARIABLES member, purse, till, guest, bread
vars == <<member,purse,till,guest,bread>>
Init == member=3 /\ purse=0 /\ till=0 /\ guest=1 /\ bread=2
Fund == member>1 /\ purse<2 /\ member'=member-1 /\ purse'=purse+1
        /\ UNCHANGED <<guest,till,bread>>
Buy == purse>0 /\ bread>0 /\ purse'=purse-1 /\ bread'=bread-1
       /\ till'=till+1 /\ UNCHANGED <<guest,member>>
Next == Fund \/ Buy \/ UNCHANGED vars
Safe == member+purse+till=3 /\ guest=1 /\ bread+till=2 /\ member>=1
====
