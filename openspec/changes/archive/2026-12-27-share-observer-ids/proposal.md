# Share repeated rule identifiers in observer events

## Why

The built-in collector duplicates the full rule ID for every selected hit
before decision admission. Successful assignments can repeat the same ID
without including it in each decision update. A small output limit therefore
cannot bound those retained strings.

## What Changes

- Store hit and action IDs as shared immutable strings. This changes the
  two Rust observer event fields from String to Arc<str>.
- Share the compiled rule ID directly. Offer one borrowed rule notification
  with default dispatch to the existing on_hit and on_action callbacks.
- Preserve the borrowed observer callbacks, event slice, ordering, and
  decision, error and JSON contracts. Do not truncate events.
- Measure long IDs for early rejection and successful repeated assignments.
