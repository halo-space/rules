## ADDED Requirements

### Requirement: Bounded compact cache key encoding

Cached compilation SHALL generate the same canonical compact JSON digest
and byte count without retaining a full encoded definition. Already ordered
values SHALL share one compact encoding for admission and key generation.
Only admitted definitions MAY participate in cache lookup or publication.

#### Scenario: A hot definition is already ordered

- **WHEN** a caller supplies a normalized value or text with ordered keys
- **THEN** compact admission and digest generation share a byte stream with bounded scratch space
- **AND** the existing key, compile limits, cache charge and per-engine execution limits are preserved

#### Scenario: An insertion-ordered value needs normalization

- **WHEN** the supplied keys are out of order at any nesting level
- **THEN** the first excessive compact write is reported in original input order
- **AND** an admitted value shares its cache entry with the equivalent normalized definition

#### Scenario: Earlier input checks reject a candidate

- **WHEN** raw text size, decoding, depth or compact size rejects an input
- **THEN** cached and uncached compilers return the same first diagnostic
- **AND** cache contents, estimated bytes and recency are unchanged
