## ADDED Requirements

### Requirement: Duplicate document keys retain their source paths

The JSON decoder, rule compiler and Flow builder SHALL locate the second occurrence of a decoded key in the same object when reading text. Paths SHALL use decoded names, zero-based array indexes and JSON-quoted brackets for ambiguous keys. Diagnostics SHALL retain the original parser line and column in the message and the path in the error snapshot.

#### Scenario: Escaped action member repeats

- **WHEN** the second spelling of a rule action payload field decodes to an existing name
- **THEN** validation, direct and cached compilation fail with InvalidSchema and the exact compile path before consuming the duplicate value
- **AND** direct JSON decoding reports InvalidJson with the same path and source coordinates

#### Scenario: Flow configuration contains a duplicate

- **WHEN** nested objects and arrays below a node configuration contain a repeated key, including a literal number marker
- **THEN** Flow returns InvalidJson with the full document path before invoking any factory
- **AND** the snapshot preserves the path without inventing a node, step or rule source

#### Scenario: Other document errors compete

- **WHEN** raw byte admission fails or malformed syntax precedes the second key
- **THEN** the existing first error, classification and location are preserved
- **AND** identical keys in distinct objects remain valid and an already collapsed value acquires no artificial source position
