# Design

## Invariant

The sum includes a reply only when the entire outcome passes per-message
checks. Even if a prefix alone would overflow, a later invalid message makes
the whole reply ineligible. Preserve its original first error until a group
failure is certain. A confirmed group failure wins at the first admitted node
and step. Addition must remain checked even at the largest representable limit.

## Boundary

The group polls admitted calls to settlement. Staging owns the additional byte
allowance and restores FIFO order only if dispatch can proceed. Once the group
has failed, discard results immediately and keep only the information needed
to calculate the exact diagnostic. Mathematical overflow of the group count
saturates the diagnostic and needs no further measurement.

The diagnostic reports the total for all valid replies, independent of
completion order. A byte-limit crossing alone cannot justify ignoring every
remaining message. Reuse previously verified lengths. Count depth and compact
bytes together for fresh staged data, including valid replies that fit.
Successful counts can be reused on dispatch. Maintain independent depth
ceilings and safe cleanup for unchecked JSON. Keep the existing message checks
as the authority for individual errors.

## Evidence

Compare identical prepared outputs before and after. Separate fresh messages,
forwarded messages, oversize batches, exact fits and late invalid entries.
Verify exact errors and successful results independently of timing. Keep
instrumentation in tests or the host, with no absolute performance gate.
