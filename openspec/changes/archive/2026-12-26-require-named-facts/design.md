# Fact boundaries

## Structure

The rules crate owns the record contract. Require string type and id and a
present data value. Reject other keys and positional forms. Keep the stream
decoder on map access, preserving typed field errors, duplicate detection
and the existing business JSON reader. Share field validation with the
owned record conversion used by Flow. Do not convert numbers through f64,
parse diagnostics as text or serialize the payload a second time.

Use `TryFrom<serde_json::Value> for Fact` for the owned conversion.
`fact::Shape` exposes a literal field name and a separate diagnostic.
This lets the Flow adapter escape names exactly once without inferring
structure from an error string. Rejecting an owned value also releases
unchecked nested data safely.

## Diagnostics

Flow owns payload array validation and indexes. For an owned object check
type, id, data and then the first unknown key in lexical order, independent
of JSON ordering features. Use InvalidMessage without a cause before observer
creation. Keep data shape, blank identities, duplicate identities and resource
budgets in the engine. Preserve both Flow and original rule error paths.

## Migration

Replace positional records with objects using type, id and data. There is
no compatibility switch. Array values inside business JSON remain valid.
