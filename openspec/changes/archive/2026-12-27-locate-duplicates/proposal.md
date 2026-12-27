# Locate duplicate JSON keys

## Why

A repeated member in a nested rule action or Flow configuration currently
reports the document root. Different objects can reuse the same name, and
the message alone cannot identify the failing object.

## What Changes

- Report the decoded member path at the second key in JSON, rule and Flow text.
- Keep the parser's original line and column, existing error codes, and
  ordering relative to admission, syntax checks, caching and factories.
- Verify paths in external snapshots across supported JSON feature sets.

## Impact

Only diagnostics for duplicate members in source documents change. There is
no new public type, wire field, dependency or runtime record policy.
