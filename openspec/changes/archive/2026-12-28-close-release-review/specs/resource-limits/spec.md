## ADDED Requirements

### Requirement: Exact final decision accounting

The runtime MAY reuse previously measured bytes of immutable decision records. It SHALL account for all JSON delimiters, record separators, final facts and statistics and preserve the original diagnostic at the first excess compact wire write.

#### Scenario: Admitted records followed by a final limit

- **WHEN** all records fit but the completed decision may exceed its limit
- **THEN** exact equality is accepted and an overrun reports the same resource, byte count and location as full decision serialization
- **AND** no action, function, selection or observer callback runs again
