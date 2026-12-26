# Reuse Flow message measurements

## Why

With eight forwarding branches at width eight, one unchanged message was
encoded 34 times. Payload and metadata underwent 68 root depth checks and
16 additional walks on drop. Staged results and retained messages use
independent budgets, but both can use the same encoded length.

## What Changes

- Retain a successful measurement on the immutable message and its clones.
- Apply current limits and charge every reservation in the original order.
- Keep unchecked disposal and fresh validation of rebuilt or joined values.
- Compare time, allocation, peak live bytes and traversals using fixed graphs.

## Impact

No public method, wire field, dependency, limit default or routing change.
Each message holds a bounded private measurement. Newly constructed and
decoded messages start without it.
