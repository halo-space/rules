# Require named fields in Flow output and counters

## Why

The derived readers currently accept a three-element array in place of Output or Stats and silently ignore additional keys. A consumer can lose fields without an error even though completion records and messages already require named objects.

## What Changes

- Accept only objects with exactly the declared fields at each Output and Stats boundary.
- Preserve input field permutations, nested paths, original error positions, message data and compact serialization order.
- Cover standalone and embedded records across the consumer JSON configurations.

## Impact

Hosts sending positional records or extra envelope fields must use the named objects. Public Rust accessors, counter types, completion variants, runtime accounting and extension points inside messages stay unchanged.
