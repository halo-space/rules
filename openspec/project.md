# Project: rules

## Purpose

`rules` is a Rust rules engine focused on decision logic and lightweight rule
orchestration. The first version exposes a stable engine API and keeps the
runtime pipeline extensible for JSON Rule IR, DSL, Decision Table, and visual
editor inputs.

## Technical Baseline

- Language: Rust
- Toolchain: 1.96.1
- Edition: 2024
- Crate shape: library crate first
- First supported input: JSON Rule IR
- First public API: `Engine::from_json(rule_json)?.execute(facts)?`

## Design Principles

- Public API stays small and stable.
- Internal pipeline is explicit: `Raw -> Typed -> Compiled -> Plan`.
- `Raw`, `Typed`, `Compiled`, and `Plan` are implementation details.
- `Engine` is the reusable runtime object.
- `Output` is the business-facing execution result.
- Observability uses `fast/fastrace`; rule output does not carry full traces.
- Runtime follows the classic rules-engine split: working memory, matcher,
  hit policy, executor. This maps to the conflict-resolution part of Agenda
  semantics in engines such as Drools.
- Matcher starts naive and can evolve to Alpha/Beta or Rete-like networks.
- Flow orchestration is a separate runtime and must not be mixed into rule
  matching.

## Reference Alignment

- Drools: reference for Working Memory, Pattern Matching, Agenda, salience,
  hit policy, and future Rete/Phreak-style optimization.
- Microsoft RulesEngine: reference for JSON rules, expression-first rules, and
  business-facing execution output.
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
- Rete / Alpha-Beta network
- Action execution side effects
