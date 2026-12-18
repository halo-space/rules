# Protect rule values and make cancellation awaitable

## Why

Post-release checks found integer rounding, unintended writes, feature-dependent
JSON and cache behavior, and gaps between input, computation and output limits.
Components waiting for I/O need a way to observe cooperative cancellation.

## What Changes

Address P0.1–P0.4 and P1.1–P1.6 in docs/issues.md. Reject invalid literals and
targets at compile time. Normalize object traversal. Bound input, temporary values,
arguments, templates and cached plans. Provide asynchronous cancellation notification.
Persistence, I/O, retries and task scheduling remain host responsibilities.
