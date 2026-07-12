# Change: Add Internal Lifecycle Propagation M9.4.6

## Why

The test-only Network currently supports ordered insert propagation, Join
paths, and `exists`/`not` frontiers, but its state is insert-only. Implementing
update or retract without an explicit invalidation model would leave stale
prefixes, witnesses, and Hits reachable after a Fact revision changes.

## What Changes

- Add internal update and retract operations to the test-only Network state.
- Preserve stable Fact handles and insertion ordinals across updates.
- Track revisions and reverse dependencies for candidate evaluations,
  prefixes, quantified frontiers, and terminal Hits.
- Invalidate old derivations before propagating an updated Fact revision.
- Rewind `exists` and `not` frontiers when their witness is updated or
  retracted.
- Extend the scan differential oracle with deterministic and generated
  lifecycle sequences.
- Correct roadmap references so this lifecycle slice is named M9.4.6; the
  earlier module-responsibility refactor already owns M9.4.5.

## Non-Goals

- No public stateful Engine API.
- No production Network integration or matcher selection change.
- No aggregate live-state limits; those are a follow-up design gate.
- No repeated firing, agenda, or action re-execution semantics.
- No compatibility aliases or fallback matcher.

## Impact

This is an internal, test-only runtime change. `Engine::from_json(rule_json)?`
and `Engine::execute(facts)?` remain stateless and continue to use the scan
matcher. Existing insert-only behavior and deterministic ordering must remain
unchanged.
