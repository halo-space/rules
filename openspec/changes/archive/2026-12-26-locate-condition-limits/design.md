# Identify where a matching failure occurred

## Boundary

Keep the origin local to the matcher. Predicate evaluation marks an error as
a condition failure. Candidate visits, index construction and binding work
remain pattern operations. Do not match on code, diagnostic text or the
resource name. Format the source only when a failed stage returns to the
rule loop, using the original declaration indexes.

## Invariants

Use the existing error context attachment so an inner variable path wins,
ordinary expression errors retain their match location and a limit retains
its resource location. Do not change candidate accounting, fallback,
short-circuiting, observers, trace interruption or Flow adaptation.

## Verification

Compare a scan and index fallback with simultaneous limits. Check original
indexes, host and value limits, cached and quantified paths, variable errors
and partial bindings. Verify both standalone and nested JSON snapshots.
