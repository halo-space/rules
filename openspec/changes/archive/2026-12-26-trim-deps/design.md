## Decisions

Compare resolved Cargo trees for the rules library with and without tracing,
the Flow library, workspace development targets and both host tools. Keep
every direct dependency with a real use. Shared workspace declarations do not
place development dependencies on the production path.

Use only fixed-offset date parsing, in-memory cache hashing and the event
macros of the optional tracing library. Keep standard synchronization for
cancellation. Keep allocation support for Flow streams and concurrent branches.
Keep the timer runtime in development targets and the consumer independently
buildable from both checkout paths and packaged manifests.

The resource client uses the standard library for polling and boxed futures
and a stream extension to collect ordered results. Keep the same inputs,
sample counts, measurement interval and host envelope.

## Verification

Compare feature trees without relying on lockfile counts. Verify production
edges independently from test builds, run a real Criterion sample, check the
workspace, isolated host tools, package resolution, examples and contracts.
