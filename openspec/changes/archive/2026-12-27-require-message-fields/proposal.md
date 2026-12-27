# Require named Flow messages

## Why

The derived message reader accepts a two-element array and silently ignores
unknown fields. Both allow a malformed transport record to enter a run
without the host noticing lost data.

## What changes

- Require exactly one payload and one metadata field in a Message object.
- Apply that rule both directly and inside completions and outputs.
- Preserve arbitrary business keys and JSON values, numeric precision,
  duplicate diagnostics, serialization order and private measurements.

## Impact

Malformed transport records become errors. No public types or dependencies
change. Flow constructors, local admission, business schemas, and the
outer representations of other records are outside this change.
