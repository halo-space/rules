# Bound Flow variable bytes

## Why

A shallow variable map can be much larger than the input message. Even when
message and buffer limits fit exactly one small message, a lazy window of
16 items with 4 MiB maps reached 70,933,040 extra live allocation bytes and
started all 16 components. Checking only the depth leaves this input unbounded.

## What Changes

- **BREAKING** Add `max_vars_bytes` to Flow `limits::Run` with a 1 MiB default.
- Check compact map bytes independently of message budgets at input admission.
- Admit a pulled batch item before pulling another so rejected inputs are freed.
- Record reproducible window measurements and document host responsibilities.

## Impact

Full Rust struct literals need the new field. Runs with larger maps need an
explicit budget. Message-only calls, JSON formats and error codes are preserved.
