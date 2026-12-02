# Issues and plan

This review keeps the framework boundary small and records the remaining work
by responsibility. The rules and Flow crates execute in memory and return
values or typed errors. Business systems own durable state and external side
effects.

## P0 — public boundary

| Issue | Owner | Plan | Status |
|---|---|---|---|
| Counters were spread across result and runner code | Framework | Keep `rules::Stats` and `flows::Stats` in dedicated `stats` modules. | Done |
| Flow transport values lacked a complete contract | Framework | Serialize `Message`, `Context`, `Route`, `Completion`, and `Output`, while retaining route validation on decode. | Done |
| Correlation and retry ownership was implicit | Host integration | Preserve opaque message metadata and document request, tenant, trace, idempotency, retry, and checkpoint responsibilities. | Done |
| Module names and responsibilities could drift | Framework | Keep one responsibility per module and use the approved compact names such as `policy`, `mode`, `rank`, `updates`, `flow::Context`, and `run::Options`. | Done |

## P1 — adoption and release quality

| Issue | Owner | Plan | Status |
|---|---|---|---|
| The reusable Flow boundary had too few end-to-end references | Documentation | Keep examples for policy routing, event routing, and document parsing through vector storage. Each example uses caller-owned components. | Done |
| Public API use was only checked from inside the workspace | Release | Build an external consumer and run formatting, tests, Clippy, rustdoc, and example smoke checks in CI. | Done |
| The separate `flows` package has no release contract yet | Release | Keep `flows` workspace-only for the current release. Reopen publication after `halo-rules` is available from the registry and the Flow API has a release decision. | Decided |

## Deferred — host-owned infrastructure

The following items stay outside the framework until a concrete host contract
requires them:

- persistence for facts, messages, documents, vectors, embeddings, or business
  data;
- durable checkpoints, recovery, message delivery, and idempotency records;
- generic retries, distributed scheduling, dynamic plugins, hot reload, and
  concurrent branch execution;
- a public persistent incremental matcher.

Each deferred capability requires a separate proposal with ownership,
failure, ordering, and resource-limit semantics before implementation.
