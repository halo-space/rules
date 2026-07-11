# Design: Module Responsibilities M9.4.5

## 1. Responsibility Map

### Compiler

- `compiler.rs`: public-internal compile pipeline only.
- `compiler/input.rs`: raw input shape and semantic schema validation.
- `compiler/json.rs`: duplicate-key-preserving JSON parsing.
- `compiler/normalize.rs`: Raw to Typed normalization and defaults.
- `compiler/condition.rs`: expression reference validation, Alpha/Join
  classification, and lookup descriptor extraction.
- `compiler/action.rs`: assign/event/invoke compilation and target validation.
- `compiler/template.rs`: JSON template compilation.
- `compiler/tests.rs`: compiler behavior tests.

### Expression

- `expression.rs`: module facade and stable internal entrypoints.
- `expression/ast.rs`: AST and builtin vocabulary types.
- `expression/lexer.rs`: source tokenization.
- `expression/parser.rs`: AST parsing and expression limits.
- `expression/analysis.rs`: references, conjunction splitting, and equality
  path analysis.
- `expression/eval.rs`: Scope, path resolution, and AST evaluation dispatch.
- `expression/value.rs`: numeric, comparison, collection, and builtin value
  semantics.
- `expression/tests.rs`: expression behavior tests.

### Runtime

- `runtime.rs`: runtime module facade and production exports.
- `runtime/context.rs`: one execution's Memory and output accumulation.
- `runtime/memory.rs`: execution-local Fact storage, handles, and type index.
- `runtime/hit.rs`: internal Hit and binding types.
- `runtime/policy.rs`: hit-policy ordering and selection.
- `runtime/condition.rs`: boolean condition boundary over expression evaluation.
- `runtime/executor.rs`: selected Hit validation and action sequencing.
- `runtime/action.rs`: assign/event/invoke action behavior.
- `runtime/template.rs`: compiled template rendering.
- `runtime/bindings.rs`: Hit binding projection and Scope construction.
- `runtime/matcher.rs`: scan matcher orchestration.
- `runtime/matcher/lookup.rs`: execution-local Join lookup.
- `runtime/matcher/budget.rs`: candidate and collection resource boundaries.
- `runtime/network.rs`: candidate Network facade.
- `runtime/network/topology.rs`: immutable Network topology.
- `runtime/network/state.rs`: candidate propagation state.
- `runtime/network/snapshot.rs`: canonical snapshot settling.
- `runtime/test_support.rs`: ScanOracle and observable snapshot conversion.

Tests move to capability-specific test modules and no longer share production
files solely because they currently use private helpers.

## 2. Dependency Direction

The dependency direction remains:

```text
public Engine -> compiler/model/runtime
compiler -> model/expression
runtime -> model/expression
test_support -> compiler/runtime/model
```

Runtime and test support SHALL NOT import Fact validation helpers from
`engine.rs`. Fact shape validation belongs to the Fact/model boundary or a
dedicated runtime input boundary.

## 3. Compatibility Boundary

The refactor keeps all current crate-private names and behavior where they are
still meaningful. It does not add public aliases or dual module paths. A move
is complete only when the old mixed implementation is removed.

## 4. Verification

After each production module move, run focused tests. Before archiving the
change, run format, Clippy, all tests, rustdoc, examples, benchmark build,
OpenSpec strict validation, and `git diff --check`.
