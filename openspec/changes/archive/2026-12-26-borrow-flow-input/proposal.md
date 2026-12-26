# Borrow a complete Flow input for preflight

## Why

Runner::check currently borrows only a message. Checking variables requires
moving an input through a one-item batch, or cloning a potentially large or
unchecked JSON tree to keep the original. A caller needs immediate validation
and the ability to move the original into a later run.

## What Changes

- Generalize Runner::check to a single borrowed input using `run::View`.
- Accept a borrowed message, a borrowed owned input, a borrowed pair or a
  pair of references. Preserve ownership on success and failure.
- Delegate lazy batch preflight to that check. Keep execution admission
  independent of any previous result and preserve shared limit ordering.

## Impact

The Rust method becomes generic. Existing `check(&message)` calls continue
to work. Execution inputs, batch ownership, error envelopes and budgets
remain unchanged. No additional check methods or runtime controls.
