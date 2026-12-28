# Pending byte defaults

## Choice

Use 16 MiB at compile time and 32 MiB at run time. Each accommodates four
maximum-sized values at the current default 4 MiB static and 8 MiB dynamic
single-value limits. The defaults are independent constants, not a formula
recomputed when a caller overrides another limit.

The host benchmark uses 1 MiB compact owned strings. Caps of 8 and 16 MiB
would interrupt, respectively, 12 static and 24 runtime values. A 32 MiB
compile cap admits all 24 static levels in the stress case. A 64 MiB run
cap allows roughly twice the retained bytes of 32 MiB in the 80-level case.
These are synthetic trade-offs, not estimates of production traffic.

## Scope

Use the existing evaluation stack, per-group charges and exact compact JSON
accounting. An expression can still allocate its current value before checking
whether it may wait. The limit does not include borrowed inputs, stored
variables, other stacks, host allocations, request queues or concurrent work.

Avoid redundant measurement when admission can be proven from existing bounds.
A later suspension must see the exact live total. Preserve overflow detection,
the first excessive compact write and evaluation order on all other paths.
Do not change unrelated limits or the host's explicit settings.

## Migration

Set either phase explicitly when supporting larger chains. Only compile
settings affect plan identity. Never silently retry rejected expressions.
