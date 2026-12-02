## P0

- [x] Split execution counters into the dedicated `stats` module.
- [x] Rename `ExecutionStats` to `Stats` without a compatibility alias.
- [x] Update public exports, observers, runtime context, tests, examples, and
      documentation to use `Stats`.
- [x] Remove redundant public prefixes and keep observer and error detail types
      under their owning modules.
- [x] Define stable Rule `Decision` and Flow message/output contracts.
- [x] Add serialization coverage for Flow boundary values where transport
      requires it.
- [x] Preserve deterministic ordering, metadata propagation, resource limits,
      and complete-result-or-error behavior.

## P1

- [x] Document correlation and idempotency responsibilities for hosts.
- [x] Add structured Flow execution counters and focused integration coverage.
- [x] Add end-to-end examples for policy routing, event processing, and a
      document-to-vector pipeline using caller-owned components.
- [x] Add external-consumer and release CI checks for `halo-rules`.
- [x] Decide to keep `flows` workspace-only for the current release. Reopen
      separate publication after the `halo-rules` registry release and a Flow
      API release decision.

## Deferred

- [ ] Do not add framework-owned persistence, durable checkpoints, or storage
      adapters.
- [ ] Do not add generic retries, distributed scheduling, dynamic plugins, hot
      reload, or concurrent branches without a concrete host requirement.
- [ ] Do not expose the internal incremental matcher as a public persistent
      runtime.
