# Maintain incremental path-local lookup indexes

Keep eligible equality lookup buckets alive across incremental insert, update,
and retract operations. The current lifecycle path rebuild invalidates each
lookup and reconstructs all candidate keys before propagation, even when one
Fact changes. Updating only the affected bucket reduces repeated key extraction
while preserving the existing scan fallback for heterogeneous or unsupported
keys.

The change remains internal to the test-only incremental matcher. It does not
change the public Engine backend or expose lifecycle APIs.
