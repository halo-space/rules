# Error snapshot boundary

## Decisions

- Treat each unversioned framework object as a closed set of names. Reject typos and unknown additions alike. Do not guess aliases, discard keys, or add an extension bag.
- Keep the current required fields and optional defaults. Flow snapshots predating the optional path remain readable. The writer preserves declared order and its existing null and omission rules.
- Decode the original map directly so unknown keys, nested values, duplicate keys and source positions remain visible. Keep the two join variants and allow either tag order. Read missing node names as an ordered array.
- Keep the outer Flow input path distinct from a rule source path and its phase-specific location. Do not recreate a live error from diagnostic data.
- Hosts that need version or tenant metadata wrap the snapshot under a separate field. A new framework field requires an updated reader before writers may send it. Strict readers reject unsupported additions.

## Trade-offs

Producers relying on ignored fields or positional arrays must change their payloads. Typed readers do not provide forward compatibility for unrecognized fields. This prevents silent loss of diagnostic context.
