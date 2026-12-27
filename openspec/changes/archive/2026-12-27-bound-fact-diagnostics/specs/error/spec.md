## ADDED Requirements

### Requirement: Fact admission bounds identity display before formatting

Built-in errors for non-object Fact data and duplicate identities SHALL display an identity field unchanged through 64 UTF-8 bytes and use `<omitted>` for a longer field. The formatter SHALL apply this independently to each displayed type and ID before copying any of that field into the diagnostic. It SHALL NOT shorten identities used in validation, matching or successful results.

#### Scenario: Shape, duplicate and input bytes compete

- **WHEN** a later fact repeats an identity and has non-object data while the byte budget is exhausted
- **THEN** the existing InvalidFact at the original facts index and data field wins and still names the actual JSON kind
- **AND** after the shape is corrected DuplicateFactId points to that index and id field before byte checks

#### Scenario: Two long identities have a common prefix

- **WHEN** distinct facts have types or IDs that differ only past the display boundary
- **THEN** duplicate detection still compares the full pair and charges the complete input on admission
- **AND** the existing fact count and shape checks keep their priority

#### Scenario: Bounded errors cross a process boundary

- **WHEN** a decision node wraps an oversized identity error
- **THEN** both the Flow diagnostic and nested rule source use bounded identity display
- **AND** direct and batched preflight, execution and snapshots preserve the rule code, phase, original fact path and corresponding Flow payload index
