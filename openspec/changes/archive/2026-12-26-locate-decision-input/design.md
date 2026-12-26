# Input and definition paths

## Responsibilities

The decision input module consumes an owned JSON array in source order.
It moves strings and the data subtree into each Fact. Required fields are
read in contract order (type, id, data). Remaining keys are unexpected,
with the lexicographically first selected independently of the map backend.
Build a diagnostic path only on failure. Share field quoting with graph
diagnostics. Do not parse Serde messages or re-encode the payload.

The rule engine continues to own identity, duplicate detection, object
data validation and input limits. The fact count check supplies the index
of the first excess item in the same way as other input limits. The Flow
error adapter translates structured fact paths only, leaving the nested
rules error intact. No additional pass over the input or rule preflight.

## Error boundary

A structural failure is InvalidMessage without a rule source. An engine
failure stays ComponentExecution with the original typed source. The outer
path is relative to the payload consumed by that decision, including after
upstream transformations. Paths for definitions keep their existing roots,
and unrelated execution errors omit path. Batch position belongs to the
observer. The payload index always names an item within one message.
