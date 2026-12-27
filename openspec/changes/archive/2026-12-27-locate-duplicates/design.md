# Duplicate diagnostics

## Boundary

The shared text reader already detects duplicates before requesting the
second value. Carry the original member names and zero-based indexes using
borrowed path segments. Format the path only when a collision is found.
Preserve Serde's original error, including its category and source coordinates.
Do not reparse the document, search the error message, or track paths in
global state. Keep the separate runtime field adapter's error contract.

## Ownership

The reader reports the location. The JSON and rule entry points keep their
existing classifications. Flow forwards the document path with its own
classification, before constructing components. The existing error and
snapshot fields carry all diagnostics. Unlocated syntax, trailing input and
depth errors still use the root. Values already materialized by a caller do
not retain duplicate keys or spelling.
