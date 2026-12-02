# Design

## Scope ownership

`halo-rules` owns bounded, stateless rule compilation and execution. `flows`
owns bounded in-memory DAG compilation and FIFO component orchestration. Both
crates return values and typed errors. They do not open databases, publish
messages, call storage services, or retain workflow state between runs.

The host owns persistence, delivery, retries, idempotency, and recovery. The
framework preserves caller metadata and deterministic output order so the host
can implement those policies without framework-specific storage types.

## Public module boundaries

Decision result structures remain in the result model. Execution counters move
to a dedicated `stats` module and use the concise public type `Stats`. The
runtime context may update `Stats`, while the stats module owns only the
counter representation and its serialization contract.

The old `ExecutionStats` name is removed without an alias. The root crate
re-exports `Stats`, and the `stats` module exposes the same type for callers
that prefer an explicit module path.

Observer lifecycle values belong to the `observer` module and use
`observer::Event`. Error location values belong to the `error` module and use
`error::Location` and `error::Phase`. The root crate keeps the primary `Error`
and `ErrorCode` entry points while namespace-owned detail types stay with
their owning modules.

## Transport and correlation

`Fact` and `Decision` remain the rules boundary values. Flow messages carry a
JSON payload and caller-owned metadata. The next implementation phase adds
stable serialization coverage for `Message`, `Context`, `Route`, `Completion`,
and `Output`. Completion values use a tagged JSON shape, and route
deserialization reuses route validation. The metadata convention for request,
tenant, and correlation identifiers remains caller-owned. The framework does
not generate business IDs or persist them.

## Observability

Rule counters, observer callbacks, Flow node/step context, and typed errors
remain execution-local. Follow-up work may add structured Flow counters and
diagnostic summaries without putting tracing backends or business audit
storage into either crate.

Flow counters belong to a dedicated `flows::stats::Stats` value. `Output`
contains that value, while `Runner` only updates it during scheduling. The
counter set remains small and deterministic with `steps`, `emits`, and
`completions`.

Hosts should pass opaque request, tenant, trace, and idempotency values through
`Message` metadata. The runtime preserves those values across routes. Hosts
decide whether a component error is retryable and where idempotency records or
workflow checkpoints live.

## Delivery order

1. Finish the `Stats` module split and update all public and internal names.
2. Freeze and test Rule and Flow transport contracts.
3. Add correlation and observability guidance with focused integration tests.
4. Complete crate metadata, external-consumer checks, CI, and scenario
   examples. Decide whether `flows` should be published separately.
5. Reconsider concurrency, retries, or recovery only after a concrete host
   workflow requires them.
