# Design

`docs/capabilities.md` is the single source for the current capability matrix.
Each row identifies the owning crate or host, the public entry point when one
exists, and the current status. The architecture document uses the matrix to
explain runtime boundaries. The release document uses it to describe what a
consumer can depend on in the published packages.

Current support, host-owned work and planned work use separate sections so a
future feature is not confused with a supported API. Historical version notes
remain useful for migration, but they are labeled as historical and do not
define the current surface.
