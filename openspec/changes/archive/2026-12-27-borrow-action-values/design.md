# Action value admission

## Order

Keep quota checks first. For assignment evaluate once, resolve the binding,
validate parent containers and the final field or index, check the resulting
fact depth, then charge the full update in wire order. An admitted update owns
its value and the live fact keeps an independent copy. The next action reads
that write. Never mutate input through borrowed references.

For templates keep envelope, separator, key, expression, composed depth and
field charging in their current order. Share rendering with command arguments.
Interpolation keeps its string escaping and incremental charging rules. Do not
preflight later fields or charge a whole template before the first expression.

## Ownership

Expose the evaluated operand inside the crate. Keep existing callers that
require a JSON value on the owning entry point. Serialize borrowed data and
completed list items directly for admission. Owned host results and previously
constructed variables may require storage during evaluation. Do not rerun
expressions. Preserve the final decision-size check after all committed actions
because an assignment can shrink a fact.

## Verification

Measure separate release binaries for heap cost and latency. Compare complete
decisions, failure locations and attempted bytes, host calls and observer
order across JSON feature sets, including aliasing and simultaneous errors.
