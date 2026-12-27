# Compact join keys

## Why

Repeated leading equalities currently copy the same wide numeric key per
candidate and per component. Even distinct columns cause the stage to keep
a second copy of each normalized wide integer until the join finishes.

## What changes

- Keep the first occurrence of each oriented lookup descriptor. Retain all
  source predicates in their original order.
- Bound retained composite bucket storage independently of key width. Use
  the immutable input for exact verification of any hash match.
- Measure repeated, shared and distinct columns and compare results against
  the pre-change matcher, including failures and visit limits.

## Impact

Internal rule compilation and matching only. No new setting, public type,
JSON field, or change to the order or cost of logical visits.
