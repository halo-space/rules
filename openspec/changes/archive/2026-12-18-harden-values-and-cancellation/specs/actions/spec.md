## ADDED Requirements

### Requirement: Writable path syntax

Assign targets SHALL use identifiers, quoted keys and non-negative integer indices on a bound fact. Expressions, optional steps, bare envelopes and root identity writes SHALL fail compilation.

#### Scenario: Arithmetic as a target

- **WHEN** an assign names o.price + 1 as its target
- **THEN** validation returns a target error before execution

#### Scenario: Quoted key

- **WHEN** a business key containing punctuation is written through a quoted subscript
- **THEN** subsequent reads using the same syntax see the update
