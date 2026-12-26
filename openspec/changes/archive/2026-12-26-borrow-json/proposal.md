# Borrow JSON text at admission

## Why

Converting a borrowed string to a JSON source currently allocates a copy of
the entire document before a rule or graph can reject it by length. The
rejection cost grows with input size even for a small byte limit.

## What Changes

- Let JSON sources borrow UTF-8 text through decoding and move owned text.
- Keep existing entry points, strict decoding, cache order and error envelopes.
- Measure rejection allocations for the decoder, rule compiler and Flow host.

## Impact

Ordinary callers keep passing strings or owned values. Code naming `Source`
in type signatures must account for its lifetime. Explicit `Text` construction
uses `Cow<str>`. Neither plans nor errors borrow from the source.
