## ADDED Requirements

### Requirement: Observed rule shadowing

The host coverage report SHALL attribute a successful case with matches and no selection to competing selected rules under first or priority. It SHALL count affected cases and hits by rule, distinguish higher rank from earlier declaration, and identify a deterministic sample and winning rule positions with bounded detail.

#### Scenario: Competing rules

- **WHEN** first chooses a higher rank or an earlier declaration at equal rank, or priority chooses the highest rank group
- **THEN** each suppressed rule records the cause and the winning rule positions in declaration order, with an explicit omitted count if capped
- **AND** a rule selected in other successful cases is partially shadowed, while one never selected is fully shadowed only for the observed sample

#### Scenario: Excluded cases

- **WHEN** a declaration is disabled, unreached, unmatched, selected with more hits than selections, or part of a failed case
- **THEN** it contributes no shadow for that case
- **AND** all and unique never imply cross-rule shadowing, and the tool does not execute cases again or change exit status
