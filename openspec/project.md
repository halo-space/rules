# Project: rules

## Purpose

This repository contains a Rust decision engine in `rules` and a separate
lightweight DAG orchestration runtime in `flows`. The project is still under
active design; it keeps small APIs while Rule IR and flow semantics are
validated.

## Technical Baseline

- Language: Rust
- Minimum Rust: 1.97.0
- Development toolchain: stable Rust 1.100.0
- Edition: 2024
- Crate shape: library crate first
- First supported input: JSON Rule IR
- First public API: `Engine::from_json(rule_json)?.execute(facts)?`

## Design Principles

- Rust implementation follows `docs/rust-guidelines.md`, including making
  invalid correlated states unrepresentable without mechanically replacing
  valid booleans or optional data.
- Public API stays small. Compatibility is declared only after the first
  released contract; early design changes are made directly.
- Internal pipeline is explicit: `Raw -> Typed -> Compiled -> Plan`.
- `Raw`, `Typed`, `Compiled`, and `Plan` are implementation details.
- `Engine` is the reusable runtime object.
- Plan caching is explicit and caller-owned; the runtime has no global cache.
- `Decision` is the business-facing execution result.
- Observability uses the synchronous `Observer` contract and the optional
  `tracing` adapter; rule decisions do not carry full traces.
- Runtime follows the classic rules-engine split: working memory, matcher,
  hit policy, executor. This maps to the conflict-resolution part of Agenda
  semantics in engines such as Drools.
- Matcher uses an execution-local fact type index, ordered Alpha/Join predicates,
  lazy Alpha reuse for mixed conditions, and a conservative execution-local Beta
  equality lookup for string, boolean, canonical numeric, and ordered composite
  keys. Broader indexes and Rete-like networks remain future work.
- Matcher optimizations require deterministic Criterion baselines before their
  supported key or incremental scope is expanded.
- A test-only incremental matcher currently validates multi-Pattern one/exists/not,
  Join propagation, ordered witnesses, and negative invalidation against the
  scan oracle; Engine execution remains on the scan matcher until lifecycle
  parity, live-state limits, and propagation-time limits pass.
- Compilation limits apply per expression; controlled Rule definitions do not
  currently have aggregate document, rule-count, or total-AST budgets.
- Each execution bounds Facts, candidate visits, partial bindings, and Hits
  through caller-configurable `Limits`.
- Flow orchestration is owned by the separate `flows` crate, depends on
  `rules`, and must not be mixed into rule matching.

## Reference Alignment

- Drools: reference for Working Memory, Pattern Matching, Agenda, salience,
  hit policy, and future Rete/Phreak-style optimization.
- Microsoft RulesEngine: reference for JSON rules, expression-first rules, and
  business-facing execution decision.
- gengine: reference for future DSL-to-AST loading and salience-oriented rule
  execution.
- RuleGo: reference for future JSON flow/node orchestration and relation-based
  routing.

## Out of Scope for M1

- DSL parser
- Decision Table compiler
- Visual editor integration
- Flow runtime
- Stateful working memory
- Production shared-node Rete / Alpha-Beta implementation
- Action execution side effects
