# Change: Document cancellation and error boundaries

## Why

The runtime already exposes stable error codes, rule causes, batch ordering,
cooperative cancellation and deadline checks. Host applications still need a
single contract for classifying these results and deciding when a new attempt
is safe.

## What changes

- Document the public error classes for rules and Flow.
- Define the meaning of `std::error::Error::source()` at the Flow decision
  boundary.
- Document batch result ordering, cancellation and deadline behavior.
- State that retries, idempotency, persistence and message delivery remain
  host responsibilities.
- Add regression tests that lock the public error and control semantics.

## Non-goals

- No retry loop, persistence layer, idempotency store or cross-process
  transport is added to either crate.
- No new compatibility aliases or alternate error names are introduced.
