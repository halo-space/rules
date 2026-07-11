# Change: Add Insert-Only Alpha Network M9.4.2

## Why

M9.4.1 removed raw Fact positions from bindings and added a scan oracle. The
next safe step is to prove immutable topology, execution-owned node state, and
Fact insertion without switching the production matcher or implementing the
full multi-Fact network at once.

The first candidate network must preserve observable scan order and strict
error precedence. Fact-first propagation can discover a later-rule error before
the scan matcher would report it, so node evaluation results must be settled in
canonical rule and Fact order before they become a snapshot.

## What Changes

- Add a crate-internal candidate Network and State compiled only for tests.
- Compile rule-local Fact type entries and ordered Alpha paths for rules with
  exactly one Pattern, cardinality one, and only Alpha predicates.
- Add insert-only Memory construction so Facts receive stable handles as they
  arrive.
- Route inserted Facts only to paths for the same Fact type and store ordered
  predicate results in execution-owned state.
- Settle stored results in rule order and Fact insertion order to create Hits,
  apply existing limits and hit policy, and produce MatchSnapshot.
- Compare initial and later insert snapshots with ScanOracle.
- Reject unsupported rule shapes explicitly; do not use scan fallback.

## Impact

- Engine::execute and the production scan matcher do not change.
- The candidate network is not public, not stored in Plan Cache, and not
  compiled outside crate unit tests.
- JSON Rule IR, Output, actions, and public API remain unchanged.
- Multi-pattern Join, exists, not, update, retract, shared nodes, and production
  resource enforcement remain future M9.4 slices.
- No Matcher trait, compatibility backend, or runtime selection flag is added.
