## Safety

Indexing is only a hint. Before building buckets, require that false fits as
a compact JSON value. True is smaller and selected candidates still execute
the original condition. Handle empty inputs without probing any prefix.
Use the expression layer's per-value checks for scalar data, including the
original numeric encoding, and for borrowed identity strings. Only the final
path value is read. Container keys and paths of unknown safety fall back.

## Fallback

An unsafe candidate prevents a stage-wide index. An unsafe prior key disables
narrowing only for the corresponding binding. A speculative check never
surfaces an expression error: the ordered evaluator decides whether a key is
reached, which operand runs first and where failure is attributed. This also
protects later composite keys behind an earlier false predicate. Keep the
compiled descriptor limited to plain fields. Quoted keys exercise the normal
ordered path independently.

## Accounting

Bounds for individual values are immutable across checks. Probe no functions
or variables and retain no per-run values in a plan. Every candidate inspected
while building counts once, including the first unusable key. Earlier work is
not refunded on fallback. Only real bucket visits or ordered inspections then
consume further visits. The max_visits budget measures work and can therefore
differ across strategies, independently of value semantics.
