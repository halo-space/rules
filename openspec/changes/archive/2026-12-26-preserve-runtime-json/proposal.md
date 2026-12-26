# Preserve business JSON in runtime records

## Why

With arbitrary precision enabled, a business object named like a Serde number
marker can change into a number or fail to decode. This affects both text and
intact JSON values in rules and Flow. Buffering a tagged completion before
reading its message can also erase the distinction in the opposite direction.

## What Changes

- Reuse the literal-key reader for every runtime business field and both Flow maps.
- Decode completion messages directly, independently of the position of the tag.
- Reject duplicate decoded keys in business objects rather than silently losing data.
- Keep the JSON wire shape, document decoder and runtime admission budgets unchanged.

## Impact

A shared Serde field adapter is available to both crates. Duplicate business
keys in runtime JSON text now fail. Already lossy host-side values cannot be
reconstructed.
