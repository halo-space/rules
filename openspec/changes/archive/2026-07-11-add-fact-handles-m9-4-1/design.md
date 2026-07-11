# Design: Stable Fact Handles and Scan Oracle M9.4.1

## 1. Handle Model

Define a private crate-level FactHandle value with these properties:

- copyable, comparable, hashable, and opaque outside the runtime module;
- allocated monotonically while a Memory is constructed;
- assigned in the same order as the validated input Facts;
- never exposed through Matched, FactRef, Output, or errors;
- used as the only identity stored in matcher bindings and candidate indexes.

M9.4.1 uses the handle ordinal as the stable identity for one immutable Memory.
Revision tracking and handle allocation across a persistent lifecycle are a
later M9.4 slice. This change must not fake update/retract semantics by exposing
or depending on vector positions as binding identity.

## 2. Memory Ownership and Resolution

Memory owns the mapping between handles and Fact storage:

    Fact input order
      -> FactHandle allocation
      -> Fact storage
      -> type to ordered handles index

The runtime exposes private resolution operations rather than raw storage
positions:

- fact(handle) for immutable reads;
- fact_mut(handle) for the existing controlled assign action;
- candidate_handles(fact_type) for ordered matcher candidates;
- into_facts() for the existing Output order.

The storage layout may remain contiguous for this slice, but no caller may
derive a binding by treating a handle as a vector index. This keeps the identity
boundary ready for later slots and retraction without changing the matcher
contract again.

## 3. Matcher Conversion

Every internal reference currently represented as usize changes together:

- Bindings values become FactHandle;
- Pattern candidate collections become ordered handle slices or vectors;
- Alpha cache keys use FactHandle;
- Join lookup buckets contain handles;
- scope construction resolves handles through Memory;
- Hit construction and action execution resolve handles through Memory.

There is no parallel usize binding alias. Local collection indexes used only
for iteration remain ordinary usize values and are never stored in bindings,
lookup buckets, or Hits.

## 4. Canonical Match Snapshot

The test-only snapshot representation compares observable matching semantics,
not internal handles:

    MatchSnapshot
      -> ordered Matched entries
      -> rule id
      -> binding name to FactRef

A snapshot may also carry the exact Error returned by scan matching. The
harness compares error code, rule id, path, and message because strict
expression errors and their precedence are part of the current contract.

## 5. Scan Oracle

Add crate-internal test support, compiled only for unit tests, with two roles:

- a fixture operation list for valid insert, update, and retract changes;
- a ScanOracle that owns the current fixture Facts, applies operations in order,
  rebuilds a fresh Memory, runs the existing scan matcher and hit policy, and
  returns a canonical MatchSnapshot.

The oracle deliberately rebuilds state after each operation. It does not claim
to implement incremental behavior; it supplies the expected result for the
next M9.4 implementation slice.

The helper is not a public module, feature flag, runtime fallback, or Matcher
trait. Future incremental tests call the oracle and their candidate backend
directly, then compare snapshots after every settled operation.

## 6. Semantic Guardrails

- Fact type candidate order follows validated input order.
- Handle conversion does not change candidate, binding, Hit, or action order.
- Lookup construction and probing retain existing execution-local ownership.
- Existing exists/not short-circuit behavior remains in the scan matcher.
- The complete Fact batch is validated before scan matching, as it is today.
- No action mutation triggers a second match pass.

## 7. Verification

Add tests for:

1. interleaved type indexes returning handles in input order;
2. handle reads and mutable reads resolving the intended Fact;
3. matcher output remaining identical after the binding conversion;
4. scan oracle snapshots across a deterministic operation sequence;
5. strict error snapshots retaining their current metadata.

Run the full Rust and OpenSpec validation suite. No benchmark backend switch is
part of this change.
