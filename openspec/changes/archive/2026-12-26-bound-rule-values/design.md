## Boundaries

Use the same safety ceiling as JSON definition decoding. Count a scalar as
zero and a container as one plus its deepest child. Fact data starts at its
own root. The Fact envelope, the input array and a leading binding or explicit
data qualifier on an assignment target do not count. Each resolved target
step adds one enclosing container. Validate a target before checking the
inserted value so invalid paths keep their existing errors.

Keep the expression budget lazy. A configured smaller expression limit applies
when the expression is reached, including host returns. A larger configured
limit cannot remove the structural ceiling on JSON values. This change does
not adjust parser nesting or the shape of the decision envelope.

## Ownership

One admission function takes ownership after host conversion. Keep the order
of count, identity, shape and byte checks. Check depth before recursively
encoding each data value. On failure, dispose of every received fact,
including unchecked siblings. The callback adapter owns any rejected result
until it can safely be discarded. Host-owned inputs that never enter the
engine remain the caller's responsibility.

## Diagnostics

Use the existing limit location and attach the fact or action source path.
Keep the function result depth diagnostic for both phases. Avoid starting
observation for rejected inputs or recording a failed action as completed.
