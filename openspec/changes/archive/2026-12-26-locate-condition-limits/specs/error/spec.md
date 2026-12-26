## ADDED Requirements

### Requirement: Runtime condition limits distinguish evaluation from pattern work

A limit reached in a `where` expression SHALL identify `rules[i].when[j].where`
using the original declaration indexes.
An existing, more specific variable expression path SHALL take precedence.
Index construction, candidate visits and partial binding limits SHALL identify
`rules[i].when[j]`. Attribution SHALL preserve evaluation order, the rule ID,
resource name, limit phase and original code.

#### Scenario: A condition reaches a resource limit

- **WHEN** a reached predicate exceeds a value, argument, function call or function result budget
- **THEN** the source path ends in `.where` while `location.phase` is `limit` and `location.path` is the resource name
- **AND** ordered scan and fallback report the same expression source when evaluation is reached

#### Scenario: A pattern exhausts a budget separately from a condition

- **WHEN** an index build, candidate visit or partial binding fails on a pattern with a condition
- **THEN** the path identifies the pattern without `.where`
- **AND** an earlier visit failure still precedes evaluation or a host call

#### Scenario: A condition evaluates a variable

- **WHEN** a lazy variable fails while being evaluated from a condition
- **THEN** the failing declaration keeps `rules[i].vars[k].expression` as its source

#### Scenario: A matching limit crosses a process boundary

- **WHEN** a rule engine or Flow decision reports a matching limit
- **THEN** ordinary, observed and explained failures agree with the round-tripped rules snapshot
- **AND** Flow preserves that snapshot in `source` alongside the node and step without inventing an outer payload path
