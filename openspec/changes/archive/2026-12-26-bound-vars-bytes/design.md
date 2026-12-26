# Flow variable admission

## Accounting

Use one configurable cap per invocation. A nonempty map costs its compact
UTF-8 JSON length, including keys and punctuation. Empty means no variables
and costs zero. Do not charge the optional transport envelope. Reuse the
message counting writer with checked arithmetic and stop on excess. Check
all root depths before serialization, after the message reservation.

A 1 MiB default keeps admitted variable encodings within 16 MiB in a full
default maximum window of 16. A shared batch counter would let scheduling
change which item succeeds. A per-branch charge would penalize graph shape
even though components borrow the same map. Neither is appropriate.

## Lifetime

Run admission synchronously as each input is pulled into the ordered window.
Retain only admitted inputs or the rejection for that slot. Terminal error
callbacks still run when the item is polled. Preserve width and entry error
priority, per-item isolation and the lazy, non-prefetching preflight stream.
The borrowed single-message check continues to use empty variables.

## Host boundary

The framework controls accepted encoded size, not allocation size. At equal
1 MiB per item with width 16, 4,096 and 65,536 keys gave peaks of 20,601,392
and 77,311,280 bytes including lazy construction. The host limits raw and
decoded input, key counts, upstream buffering, window width, simultaneous
runs, retained results and process memory. Keep instrumentation in ci.
