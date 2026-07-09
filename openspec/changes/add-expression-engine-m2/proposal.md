# Change: Add Expression Engine M2

## Why

Rules need a safe expression engine before matcher and action execution can be
implemented. Pattern `where` clauses, action values, flow edge conditions, and
Decision Table cells should all compile to the same expression AST.

## What Changes

- Add an internal expression module.
- Add lexer and parser for a safe expression subset.
- Add AST for literals, paths, unary operations, and binary operations.
- Add evaluator for JSON-backed scopes.
- Support string, number, boolean, and null literals.
- Support field paths such as `order.amount`.
- Support comparison operators: `==`, `!=`, `>`, `>=`, `<`, `<=`.
- Support logical operators: `&&`, `||`, `!`.
- Add tests for parsing and evaluation.

## Impact

- Enables M3 matcher work to compile `where` strings into AST.
- Does not expose expression internals as public API yet.
- Does not implement function calls, templates, arrays, objects, arithmetic, or
  safe navigation yet.
