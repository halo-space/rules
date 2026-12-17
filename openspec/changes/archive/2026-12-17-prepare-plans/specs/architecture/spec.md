## ADDED Requirements

### Requirement: shared JSON decoding and package isolation

Both packages SHALL use one duplicate-key rejecting JSON parser. Their packaged sources SHALL build outside the checkout without parent source includes.

#### Scenario: escaped duplicate key in a nested object

- **WHEN** a nested object repeats a decoded key in either definition
- **THEN** parsing fails before constructing the plan
