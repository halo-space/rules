# Design: Runtime Boundaries and Strict Input Validation

## Scope Decision

This change does not add aggregate limits for Rule JSON bytes, rule count,
Pattern count, Action count, template nodes, or total compiled AST nodes. Rules
are controlled configuration in the current deployment model, and the existing
per-expression limits remain the compilation boundary.

Execution receives separate protection because fact sets and candidate scans
vary per call and can dominate latency even when a rule produces few or no
bindings.

## Execution Accounting

`Limits` adds two execution-only fields:

```rust
pub max_facts: usize,
pub max_candidate_visits: usize,
```

Defaults are intentionally generous for server deployments: 1,000,000 Facts
and 10,000,000 candidate visits per execution. Hosts can override both through
the existing explicit Limits constructors.

The Engine checks `max_facts` immediately after converting the caller input and
before validating identities or building Memory indexes.

A candidate visit is counted when matcher logic inspects a candidate Fact for a
Pattern condition, or when an eligible Join lookup inspects a candidate while
building its execution-local buckets. The counter is aggregate across all rules
in one `Engine::execute` call. Cached Alpha results do not consume a second visit
because the candidate is not re-evaluated. Exceeding either boundary returns
`ResourceLimitExceeded`; candidate-visit errors retain the active rule ID.

Both fields are execution-only and therefore do not participate in Plan Cache
identity.

## Duplicate JSON Object Keys

Rule JSON is parsed through a recursive Serde visitor that constructs
`serde_json::Value` while checking each object before insertion. A repeated key
returns `InvalidSchema` instead of allowing `serde_json::Map` to overwrite the
earlier value. Syntax and EOF failures remain `InvalidJson`.

The check applies uniformly to Rule IR fields, metadata, Patterns, Actions, and
template objects.

## Identifier Validation

The expression lexer remains the source of truth for identifier syntax:
`[A-Za-z_][A-Za-z0-9_]*` excluding `true`, `false`, `null`, `in`, and `not`.
Pattern normalization calls that shared predicate and rejects an invalid `as`
value with `InvalidSchema` before expressions or Actions are compiled.

## Template Delimiters

Every literal text segment encountered before an interpolation is checked for
an unmatched `}}`, not only the final remainder. Delimiters inside a quoted
template expression remain valid and continue to be handled by the quote-aware
closing-delimiter scanner.

## Stack-Safe Composite Equality

Array and object equality uses an explicit vector of traversal frames. Each
frame resumes one collection after its current child, so auxiliary memory grows
with nesting depth rather than collection width. Evaluation remains
left-to-right and preserves existing short-circuit and strict-type error
semantics. Object key-set equality is checked before any object values, matching
the current behavior.
