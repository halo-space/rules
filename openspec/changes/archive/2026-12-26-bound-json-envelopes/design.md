# Local values and complete documents

## Boundaries

Local checks continue to count business roots independently. An explicit
`rules::json::encode(&record, max_bytes)` prepares one compact byte vector
for the host. The caller chooses the final envelope and transport byte
limit. No data leaves the process until the caller takes the accepted
bytes. Receive into the expected type using ordinary serde_json decoding.

## Encoding

Count actual map and array openings and closings in a private Serde
formatter. Reject the 128th opening before descending into the child.
Empty containers count. Escaped strings, field names and numeric tokens
are scalars. Reject opaque raw fragments which would bypass the counter.
Reuse the existing bounded byte writer. Order failures by the first attempted
operation, checking a container before its opening delimiter is written.

Do not build a Value tree, normalize keys, clone the input, parse emitted
text, disable recursion guards or maintain per-record depth offsets in
production. An early error releases only the encoder's private buffer.
Resource errors identify JSON depth or JSON bytes. Other encoding errors
identify invalid JSON. A host serializer remains responsible for its schema
and its own recursion.

## Verification

Compare default typed decoding at the exact ceiling and one layer over for
facts, lists, decisions, messages, metadata, completions, output, variables
and an extra host wrapper. Exercise byte limits, precision, real and escaped
keys, unchecked deep inputs, rejection followed by reuse, and local disposal.
