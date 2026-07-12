## Context

`Output` currently aggregates the successful result of applying a compiled
rule set to Facts: matched rules, resulting Facts, emitted events, updated Fact
paths, and host invocations. In business terms this is the decision produced by
the engine, not a generic transport output.

The test-only stateful candidate currently lives under `runtime/network` and
uses `Network` for an immutable collection of Fact-type entries and source-
ordered rule paths. It has no shared Alpha/Beta node graph, Agenda, segment
linking, or Phreak execution. Measurements and lifecycle behavior are about an
incremental matcher, so Network terminology is misleading.

## Goals / Non-Goals

**Goals:**

- Make the public result name express the rules business domain.
- Describe the stateful candidate by what it does: incremental path matching.
- Keep local internal names concise and avoid repeating containing modules.
- Complete the rename across code, tests, examples, benchmarks, active specs,
  and current documentation.
- Preserve all runtime and serialization behavior.

**Non-Goals:**

- A public long-lived Runtime API.
- Match lifecycle callbacks or a new result container.
- Moving incremental indexes into the public Plan contract.
- Any matcher algorithm, performance, or resource-boundary change.
- Compatibility aliases for `Output`, `Network`, `Topology`, or old Limits
  fields.

## Decisions

### 1. Use Decision for the business result

The model file becomes `result.rs` and exports `Decision`. Engine execution
and one-shot evaluation return `Result<Decision, Error>`. Existing fields and
their JSON names remain unchanged, so consumers still receive rule-set identity,
Facts, matches, events, updates, and invocations with the same serialization.

Local bindings, examples, assertions, and documentation use `decision` where
they refer to this result. Generic lowercase `output` remains valid only when it
describes prose or another subsystem's own concept, such as the flow runner.

### 2. Use incremental as the internal capability boundary

`runtime/incremental.rs` owns mutation, propagation, derived records, match
settlement, and lifecycle tests. The immutable Fact-type/path lookup is an
`Index` declared in `layout.rs`; callers read it through a local `index` binding.
The mutable owner remains `State`, and each path continues to own `Records`.

This produces contextual names such as `incremental::Index`, `State::load`, and
`Records` without repeating `Incremental` in every type or function.

### 3. Keep benchmark-only names operational

The hidden Criterion entry point is `benchmark::Lifecycle`, because it exists
only to build settled lifecycle fixtures and apply update/retract operations.
Criterion group and scenario IDs use `incremental` rather than `network`.

### 4. Remove Network from resource vocabulary

Limits fields become `max_evaluations`, `max_frontiers`, and
`max_dependencies`. Diagnostics name the measured resource directly. The
numeric defaults, ownership, overflow checks, and rollback behavior do not
change.

## Risks / Trade-offs

- **The public type rename is source-breaking.** -> The project is in early
  design and explicitly forbids compatibility aliases; examples and adapters
  migrate in the same change.
- **Historical milestone documents used Network terminology.** -> Active specs
  and current architecture text are updated; archived change history remains a
  record of the terminology used at that time.
- **Decision could be confused with a single matched rule.** -> Its fields and
  docs define it as the aggregate decision for one engine execution.

## Migration Plan

1. Strictly validate this change.
2. Rename the public model and all Rust consumers.
3. Move the internal module and rename its path lookup owner.
4. Rename Limits fields, diagnostics, benchmark types, and scenario IDs.
5. Update active specs, examples, tests, and current documentation.
6. Run complete Rust, benchmark, and OpenSpec verification.

## Open Questions

None. Stateful public semantics remain a separate future design change.
