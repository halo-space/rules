## ADDED Requirements

### Requirement: Field storage does not multiply input data

Storing independent reads of the same immutable JSON field SHALL NOT copy
the field payload per variable. Slot bookkeeping MAY grow with the number of
distinct declarations. Measurements SHALL separate input construction and
compilation from execution and compare allocation peaks with an alias control.

#### Scenario: Many declarations read a large string

- **WHEN** a predicate requests 48 distinct variable paths to the same 64 KiB input string
- **THEN** the evaluator stores the input by reference without retaining 48 copies of its bytes
- **AND** original expression inspection and all observable outcomes are preserved
