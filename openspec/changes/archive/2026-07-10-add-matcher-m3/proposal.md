# Change: Add Matcher M3

## Why

The engine can parse expressions, but `execute` still returns no matches. The
next step is to connect compiled pattern conditions to runtime facts so rules
can produce business-visible `matched` output.

## What Changes

- Add a runtime matcher.
- Compile pattern `type`, `as`, and `where` into structured patterns.
- Evaluate pattern `where` expressions against fact bindings.
- Support multiple patterns per rule using simple binding expansion.
- Return matched rule IDs from `Engine::execute`.
- Keep action execution out of scope.

## Impact

- `Engine::execute` becomes useful for condition-only rules.
- Matcher remains intentionally simple and replaceable.
- Later M4 can add hit policy ordering and conflict behavior.
