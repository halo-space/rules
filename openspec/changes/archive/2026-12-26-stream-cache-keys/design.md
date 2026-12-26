# Share admission work on cache lookups

## Boundaries

The JSON reader owns input checks. Compact accounting stops at the first
write exceeding the budget, in the supplied object order. Sorting first
would change the reported attempted size under insertion-ordered maps.
A normalized input can feed both the budget and a bounded digest writer
in one encoding. For out-of-order objects, admit in original order and
stream the normalized representation separately.

The cache owns its key and bounded batching of small writes. The input
digest and compact length must equal the existing compact JSON reference.
Lookup borrows the ID and schema from the admitted value and uses the same
hash and equality as an owned entry. Only misses copy these fields. Keep
compile limits, payload charges and the host-function bypass intact. Finish
admission and key generation before acquiring the cache mutex. Uncached
compilation and general JSON decoding need no digest.

## Verification

Measure allocations separately from wall time. Warm up the same cache and
prepare inputs outside measurement. Compare structured and text inputs,
large fragments and many small fragments. Test byte-for-byte identity,
ordering, duplicate keys, nesting, compact overflow, isolation and recency
with default, precision and ordered maps. Avoid machine-specific gates.
