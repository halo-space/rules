# Design: Recursive Composite Equality

## Equality Contract

Equality remains strict by JSON type:

- null compares only with null;
- booleans compare only with booleans;
- strings compare only with strings;
- numbers compare only with numbers through exact `compare_numbers` semantics;
- arrays compare only with arrays;
- objects compare only with objects;
- any cross-type pair returns `ExpressionEvaluation`.

Arrays are equal when their lengths are equal and every corresponding pair is
equal. Objects are equal when their key sets are equal and every value under the
same key is equal. Nested arrays and objects apply these rules recursively.

## Evaluation Order

Array values are compared from first to last. Object values follow the map's
stable key iteration order. Comparison stops at the first unequal pair or type
error. This keeps error behavior deterministic and avoids evaluating unrelated
later values.

## Shared Operations

`contains` already delegates each candidate comparison to `equal_values`.
Therefore `in`, `not in`, and `list.contains` receive recursive composite
semantics without a second implementation.

## Scope

This change does not add object literals to the expression grammar. Composite
values can come from fact paths, arrays, and action evaluation. Ordered
comparison of arrays or objects remains unsupported.
