# Change: Add optional path access

## Why

Rules often inspect nested data where an intermediate value may be absent or
may be a scalar. The expression language needs explicit safe navigation.

## What changes

- Support `?.` before a field or index segment.
- Safe segments return `null` when their parent is null, missing, or has an
  incompatible JSON shape.
- Plain `.` and index access keep strict scalar type errors.
- Optional paths do not enter field-only Join lookup optimization.
