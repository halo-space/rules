# Borrow arguments to read-only builtins

## Why

A list read through a fact or variable is already available to the evaluator.
Collecting every call as an owned JSON array duplicates the list even for a
length check or a first-element hit. Large and high-precision inputs amplify
the unnecessary allocation.

## What Changes

- Measure list length and membership in a host benchmark before and after.
- Keep read-only builtin arguments as expression operands until dispatch.
- Preserve custom callback signatures, limits, short circuits and diagnostics.
