# Change: Harden Runtime Boundaries and Input Validation

## Why

The current expression, binding, and hit limits protect materialized matcher
results, but an execution can still inspect an unbounded fact set or perform an
unbounded number of candidate visits without producing many bindings. Strict
Rule IR loading also loses duplicate JSON object keys before schema validation,
accepts Pattern bindings that cannot be referenced by the expression grammar,
and misses stray template closing delimiters before a later interpolation.

Composite equality is semantically correct but recursively follows caller-built
Fact values, so sufficiently deep arrays or objects can exhaust the process
stack.

## What Changes

- Bound facts accepted by one execution and candidate visits performed by the
  matcher through the existing public `Limits` configuration.
- Reject duplicate JSON object keys before Canonical Rule IR deserialization.
- Validate Pattern bindings with the expression language identifier grammar.
- Reject stray `}}` delimiters in every template text segment.
- Evaluate composite equality with an explicit work stack instead of process
  stack recursion.
- Complete the canonical OpenSpec purposes and synchronize current error and
  resource documentation.

## Impact

- Affected code: engine execution, matcher, JSON loading, Pattern validation,
  template compilation, and expression equality.
- Affected docs: public API, runtime architecture, Rule IR, expression language,
  implementation plan, and canonical OpenSpec purposes.
- Canonical JSON Rule IR fields and matcher result semantics remain unchanged.
- Plan Cache identity remains based only on compilation-affecting limits.
