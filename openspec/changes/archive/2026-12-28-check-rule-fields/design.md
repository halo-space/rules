# Field contract

## Boundary

The host attaches inspect::Fields per fact type via Compiler::with_fields.
It owns names, types and actual input guarantees. A declaration describes
Fact.data. Root id and type are strings and data denotes the business object.
Closed objects reject undeclared keys. Open objects check their declared
keys and leave extensions dynamic. Optional declarations allow absence.
Array indexes select the item shape without a length assertion.

The check traverses the parsed expressions used for inspection. Flattened
dependency strings lose types, ordering and nested template locations.
Check each applicable rule after ordinary compilation and before disabled
bodies are discarded. Include variables in declaration order, conditions,
assign targets and values, and recursive event and command templates.
Visit untaken branches, including presence tests. Do not evaluate dynamic
expressions. Static payload preparation keeps its normal behavior.

## Types and diagnostics

Use known JSON kinds for boolean predicates, operators, built-ins, comparisons,
membership and assignments. Preserve uncertainty for unchecked values, mixed
collections and custom function results. Type checks concern declared shapes
when present. Missing data, null guards, index bounds, date syntax and function
behavior remain runtime responsibilities. No interpolation result schema,
exhaustive control-flow analysis or runtime input coercion is introduced.

Use existing compile diagnostics with original source paths. The first error
is deterministic. Unconfigured compilers skip the pass. Configured compilers
bypass shared plans like registered callbacks, since disabled bodies are not
retained and field declarations are outside the rule JSON and cache key.
The engine never retains the declarations or performs a per-request check.
