# Per-candidate variable lifetime

## Scope

Keep source numbering and alias resolution in the compiled rule. Each
scope owns its initialized results. Record a source once, on its first
successful store. Reads, projections and aliases share that result. Skips
and failed evaluations cannot install a value. A switch releases all
initialized values, including dependencies, before evaluating the new fact.
A fresh scope starts empty. Failed or abandoned scopes drop normally.

## Cost

Reuse slot storage for the indexes of initialized results. Keep one
count per scope. If all slots are populated, reset them in storage order.
Avoid an allocation per candidate and avoid counters that can wrap or
leave old values alive. A fully skipped condition leaves no slots to visit.
Setup and destruction of the backing storage can still scale with the
number of independent sources.

## Verification

Measure the reset itself and warmed rule execution with zero, sparse and
dense reads. Compare old and new decisions, first diagnostics, trace
interruption, budgets and callback order, including quantified patterns,
short-circuiting, aliases, action scopes and changes of prefix.
