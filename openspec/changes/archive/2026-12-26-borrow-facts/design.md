# Design

## Input roles

The sealed `fact::Check` bound admits existing `fact::Input` implementations
and shared references to a fact, slice, vector or array. Hosts keep implementing
`Input` for conversion. They cannot replace validation. Implementing `Input` for
borrowed facts would let execution silently clone data, so these references are
accepted only by preflight.

## Validation and ownership

Borrow a single fact through `std::slice::from_ref` and pass groups as slices.
Owned checks use the same conversion and rejection cleanup as execution. Both
paths share the existing slice validator without an intermediate owned group
on the borrowed path. The host retains borrowed data, including invalid deep
trees. The library only releases rejected data it owns. Groups may still need
temporary identity and accounting state. A single fact
cannot duplicate an identity, so it only needs the normal field checks before
accounting.

Keep the current order: conversion for owned inputs, count, each identity and
shape with duplicate detection, array framing, then depth, data bytes and total
bytes per fact. Keep custom paths, the first failing index, limit location and
diagnostic message. Execution validates again and always takes ownership.

## Batches

Each requested iterator item goes through the single check. Iterating a slice
yields independent facts. An iterator of slices yields independent groups with
local indices and budgets. No collection, peeking or conversion of later items.
