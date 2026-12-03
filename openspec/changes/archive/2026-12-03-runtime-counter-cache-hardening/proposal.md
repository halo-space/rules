# Harden runtime counters and cache ordering

## Why

Execution counters currently use direct `usize` increments, and the Plan Cache
uses a saturating `u64` access clock. Extreme limits can make a counter wrap,
while a saturated clock can leave multiple entries with the same recency and
make eviction depend on `HashMap` iteration order.

## What Changes

Route runtime counter increments through checked helpers that return
`ResourceLimitExceeded` at the representable boundary. Rebase Cache recency
timestamps before the access clock reaches `u64::MAX`, preserving least-recently
used order and using the ordered cache key as a deterministic tie-breaker.

## Non-goals

The change does not add new public limits, alter normal cache capacity
semantics, or switch the production matcher backend.
