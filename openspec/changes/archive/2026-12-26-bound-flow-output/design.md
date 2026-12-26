# Separate retention from returned bytes

## Responsibilities

- Buffer owns pending and completed messages. It checks completion count,
  message depth and size, and retained bytes in the existing order.
- The output budget tracks the compact completion sequence with separators.
  It receives an admitted message length, a borrowed node ID and an optional
  route. Check the whole record before copying the ID or adding the record.
  Use checked arithmetic and compact JSON escaping. Do not walk messages again.
- At queue exhaustion resolve pending joins first. Charge the outer framing,
  graph ID, and actual stats once. This check belongs to the root output.
  Do not emit a partial output. Do not charge host serialization, reports or
  process allocations to this ceiling.
- Per-run state is never kept by the plan. A preflight cannot predict the
  output. Return ResourceLimitExceeded via the normal observer and error path.

## Alternatives

Charging the existing message allowance changes exact-fit buffering and group
staging. Sharing node strings alone still allows an unbounded expansion on
serialization. An explicit output limit separates both contracts and leaves
the public completion variants unchanged.
