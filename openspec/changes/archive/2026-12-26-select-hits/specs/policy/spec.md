## MODIFIED Requirements

### Requirement: policy sorts hits

The runtime SHALL produce the same selection as ordering the full set by rank
descending, then rule declaration and binding generation order ascending.
Only `all` requires the complete ordered result. `first`, `priority` and
`unique` SHALL select without sorting the full set. All policies SHALL finish
matching and enforce match limits before selection. The pre-selection count,
selected order, explanations, observer events and first error SHALL be preserved.

#### Scenario: higher rank wins

- GIVEN two matching rules with rank `10` and `1`
- WHEN the engine executes with hit policy `all`
- THEN the higher rank rule appears first in decision matches

#### Scenario: Separated ties and multiple bindings

- GIVEN two highest-ranked rules separated by a lower-ranked rule and multiple bindings per rule
- WHEN the policy is `priority`
- THEN both winning rules retain declaration order and each retains binding order
- AND `first` would select only the earliest binding of the first winner

#### Scenario: A later error takes priority

- GIVEN more than one hit before the final rule
- WHEN the final rule fails during matching or exceeds the hit limit
- THEN that error wins even for `unique` and `first`
- AND no selected hits or actions are reported
