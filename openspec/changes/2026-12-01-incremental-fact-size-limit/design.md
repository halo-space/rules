# Design

Fact validation owns the shared structural and serialized-size checks. The
primary Engine and incremental State call the same helper before facts enter
Memory. Size failures happen before mutation checkpoints are taken, so a
rejected insert or update leaves incremental records and revisions unchanged.
