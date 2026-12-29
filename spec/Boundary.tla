---- MODULE Boundary ----
EXTENDS Naturals
VARIABLES stock, cash, bought, sold, made
vars == <<stock,cash,bought,sold,made>>
Init == stock = 0 /\ cash = 2 /\ bought = 0 /\ sold = 0 /\ made = 0
Produce == /\ made < 4 /\ made' = made + 2
           /\ LET fill == IF sold < 1 THEN 1 ELSE 0 IN
               /\ stock' = stock + 2 - fill
               /\ sold' = sold + fill
               /\ cash' = cash + fill
           /\ UNCHANGED bought
Import == /\ cash >= 2 /\ bought < 2 /\ stock < 3
          /\ cash' = cash - 2 /\ stock' = stock + 1
          /\ bought' = bought + 1 /\ UNCHANGED <<sold,made>>
Spec == Init /\ [][Produce \/ Import \/ UNCHANGED vars]_vars
Safe == /\ cash + 2*bought = 2 + sold /\ stock + sold = made + bought
        /\ sold <= 1 /\ bought <= 2 /\ cash \in Nat /\ stock \in Nat
====
