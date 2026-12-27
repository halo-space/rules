# Bound waiting expression operands

## Why

An array built from a borrowed field copies it before its consumer needs a
JSON value. A chain of 47 pending list calls can keep 47 copies of the same
1 MiB input before a type error. Unfinished host calls, array constructors and
binary expressions also hold earlier operands while evaluating later ones.

## What Changes

- Preserve evaluated operands and their references until a consumer needs
  owned JSON. Never defer evaluation, original byte checks or depth checks.
- **BREAKING** Add `max_pending_bytes` to rule compile and run limits. Bound
  simultaneous pending owned data independently of argument and slot budgets.
- Measure waiting paths and verify order, short circuits and diagnostics.

## Impact

Complete rule limit literals need the new field. Hosts can opt into a finite pending budget. Default execution retains the
prior resource and error order. Flow controls, JSON envelopes,
normal result shapes and the borrowed host function signature stay the same.
