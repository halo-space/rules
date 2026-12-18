## MODIFIED Requirements

### Requirement: Explicit decision output

A decision node SHALL accept a Fact array and select either a full decision by default or the final Fact array through an explicit facts output. Both outputs SHALL preserve metadata and the matched or unmatched route. Invalid selections SHALL fail graph construction.

#### Scenario: Three consecutive decisions

- **WHEN** validation and risk nodes emit facts to a discount node
- **THEN** the final node sees earlier assignments and the original metadata

#### Scenario: Projected decision exceeds a rule budget

- **WHEN** a full decision exceeds its rule output budget but only facts are requested
- **THEN** execution fails before projection and retains the rule cause

#### Scenario: Shared command contract

- **WHEN** a decision node returns its complete decision
- **THEN** its payload has the same commands array and stats.selected count as direct rule execution
- **AND** the facts projection still contains only facts
