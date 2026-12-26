# Local variable slots

Only a bare path to a previous variable is an alias. Earlier declarations
are already checked for visibility and conflicts. Build a name-to-slot index
in declaration order, forwarding the resolved slot directly. Keep all
original declarations for source paths, direct dependencies and validation.
The plan holds indices and expressions, never evaluated values.

A scope owns one lazy cell per source expression. Candidate replacement
invalidates these cells. Every action creates its own scope after preceding
writes. The evaluator retains its existing demand stack and error handling.
A first bare read borrows the checked result without repeating name lookup.
Field reads and presence tests resume their own path handling.
Skipping intermediate alias reads is safe because a successful source value
already passed the same per-value limits. Array, argument, function and
output charges still apply at every consumer.

Do not collapse field projections, independent calls, arithmetic, fact roots
or payload references. They can differ in cost, errors or presence semantics.
A new aggregate cap would reject existing independent expressions and change
call order. Measure the amplification caused by names here and leave a
separate aggregate policy to a future contract decision.
