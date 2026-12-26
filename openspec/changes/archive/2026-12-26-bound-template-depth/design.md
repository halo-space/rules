# Rendered depth

Count enclosing JSON containers from the action's root object. Definition
decoding already bounds static template structure. Only a whole expression
can insert a new subtree. Text interpolation produces a scalar.

The renderer tracks the enclosing count. Evaluation retains its existing value
and call limits. If even the maximum expression depth fits in the remaining
space, skip the additional walk. Otherwise use the JSON depth checker on the
actual result before charging its output bytes or evaluating a sibling. Never
build and rescan the entire decision to check this condition.

Keep quota checks before evaluation and existing byte reservations in order.
A depth failure uses the current path and the existing limit location. The
decision adapter preserves it as the rule cause. Event, command and decision
wrappers belong to the transport boundary and do not consume business depth.
