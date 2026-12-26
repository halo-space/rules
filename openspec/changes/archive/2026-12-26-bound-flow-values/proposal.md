# Bound Flow message values

## Why

Flow can serialize or clone unchecked JSON supplied by a host or component.
A join adds a container to otherwise valid payloads. Early failure, cancellation
and dropping an unpolled future or stream may release values before admission.

## What Changes

- Check payload and metadata value depth before measuring a message.
- Apply the same ceiling to component results, staging and assembled joins.
- Release even unchecked messages without recursion proportional to input depth.

## Impact

Some deeply nested messages previously admitted will fail with an existing
limit error. Keep public constructors, input ownership, byte budgets,
scheduling, diagnostic locations and the wire format unchanged.
