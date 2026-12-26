# Share cached values across direct variable aliases

## Why

A chain of 128 names referring to a single 256 KiB string currently needs
over 32 MiB of additional live allocations. A 2,048-element string array
requires more than 262,000 allocations in the same chain.

## What Changes

- Resolve exact references to earlier variables once in the compiled plan.
- Allocate runtime slots only for independent expressions. Keep values local
  to one candidate or action and preserve declaration order for inspection.
- Check demand, error paths, budgets, host calls and allocations against the baseline.

## Impact

Internal plan and expression scope only. No wire format, public interface,
default limit or host callback contract changes.
