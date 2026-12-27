# Design

## Message boundary

A private map-only visitor admits the Message object. The existing typed
parts reader handles the two required fields with unknown fields denied.
A derived struct alone accepts sequences, even with unknown fields denied.
Forward the original map access to Serde so failures retain the record and
field paths without parsing through a generic JSON value.

## Business fields

Keep the shared JSON field reader for payload and the ordered map reader for
metadata. Explicit null is a valid payload. Metadata must be a map, and its
values may be any supported JSON, including null, arrays and arbitrary
objects. Unknown-field checks stop at the envelope. Decoded duplicate
names still fail. The private byte count is never a wire field.

## Ownership

Deserialize the complete parts before replacing a message. Successful reads
start unmeasured. Failed in-place reads leave the previous value and byte
measurement together. Preserve measured clones, bounded disposal, compact
wire bytes, the local depth limit and the existing Completion forms.

## Validation

Reproduce positional and extra fields on the baseline. Check original text,
byte streams and both borrowed and owned values, nested completion paths,
escaped names, missing fields, private measurements, and valid business data
under the default, precision, insertion-order and combined feature sets.
