## ADDED Requirements

### Requirement: Object comparison has deterministic error precedence

After checking both complete key sets for equality, the evaluator SHALL visit corresponding values depth first in ascending lexicographic order of decoded key strings. This order SHALL apply at each object level for `==`, `!=`, `in`, `not in` and `list.contains`, independently of map insertion order or enabled JSON features.

#### Scenario: A field difference competes with a nested type error

- **WHEN** two matching key sets contain both a differing value and an incompatible pair
- **THEN** the earlier key determines whether the pair differs or reports an evaluation error
- **AND** a key-set mismatch at the current object skips all value comparisons there

#### Scenario: An object is a search candidate

- **WHEN** an array or evaluated list is searched for an object
- **THEN** each reached candidate is compared to the needle in that operand order
- **AND** the first match or error stops the search while a mismatch continues at the next position
- **AND** negation applies only to a successful boolean result and preserves the original error and source path

#### Scenario: A nested value short-circuits

- **WHEN** an earlier field contains an array whose first unequal element precedes an invalid type pair
- **THEN** neither the later array element nor subsequent object fields are compared
- **AND** the order of input and output data is unchanged
