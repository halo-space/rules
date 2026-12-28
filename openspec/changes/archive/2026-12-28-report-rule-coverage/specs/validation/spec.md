## ADDED Requirements

### Requirement: Rule coverage from frozen cases

The host runner SHALL compile once and explain each validated input once using
the same fixed stubs. It SHALL report each source rule in declaration order and
exclude disabled rules from enabled totals. It SHALL aggregate successful cases
and binding counts separately without retaining business outputs.

#### Scenario: Coverage classification

- **WHEN** a suite exercises different paths and policy outcomes
- **THEN** each enabled rule contributes once to unreached, unmatched, unselected or executed according to the strongest successful evidence
- **AND** a first positive pattern lacking candidates does not test the rule while a first negative pattern can test absence
- **AND** multiple hits from one case count separately from the case itself and a selected rule with no actions counts as executed

#### Scenario: Pattern evidence

- **WHEN** an earlier pattern stops matching or a reached pattern has no candidates
- **THEN** per-pattern counts distinguish skipped, empty and passing stages using their original indexes

#### Scenario: Interrupted execution

- **WHEN** an input fails validation or execution
- **THEN** only failed-case counters, reached failure steps and bounded diagnostics reflect that case
- **AND** the runner continues with the remaining inputs without inventing a miss, a policy loss or a successful execution

#### Scenario: Result status

- **WHEN** the host requests coverage
- **THEN** coverage gaps alone do not fail the command, execution errors produce a distinct report status and invalid setup or compilation yields no coverage verdict
