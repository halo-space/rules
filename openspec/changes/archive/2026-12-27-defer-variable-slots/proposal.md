# Defer variable slots

## Why

Each fresh scope allocates storage for every independent variable, even if
evaluation reads no variable. In the baseline 128 scopes with 1,024 sources
and no reads added 128 allocations for joins and 128 for actions. The join
peak grew from 12,688 to 47,433 bytes and the action peak from 134,005 to
174,949 bytes. Reading only the last source still created the whole table.

## What changes

- Defer storage until a result is ready and its byte charge succeeds.
- Keep a lone result inline and measure sparse and dense reads before
  choosing how additional results are stored.
- Exercise candidate changes, aliases, action isolation, errors and host
  call order. Keep the public interface, budgets and compiler unchanged.
