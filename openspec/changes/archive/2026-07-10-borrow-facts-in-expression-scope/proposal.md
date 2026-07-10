# Change: Borrow Facts in Expression Scope

## Why

Matcher and Executor currently convert every bound Fact into an owned JSON
object before each expression or action evaluation. Object data is copied into
both flattened fields and a nested `data` field, so large facts are repeatedly
duplicated during Alpha, Join, assign, event, and invoke evaluation. The generic
Fact projection helper also lives in Matcher even though Executor depends on it.

## What Changes

- Replace the owned-value Scope alias with an expression-owned Scope that can
  hold owned JSON values or borrowed Facts.
- Resolve Fact envelope and data paths directly from borrowed Facts.
- Clone only the final expression result, except when a whole binding root is
  explicitly requested and must be projected as an object.
- Build Matcher and Executor scopes through the expression Scope API.
- Remove the generic Fact projection helper from Matcher.
- Preserve existing flattened field, `id`, `type`, and explicit `data` access.

## Impact

- Affected code: expression evaluator Scope, runtime Matcher, and Executor.
- Affected docs: runtime expression-scope ownership.
- Public API, Rule IR, AST, matching order, action order, and expression values
  remain unchanged.
