## MODIFIED Requirements

### Requirement: expression compilation is bounded

The compiler SHALL reject an expression before accepting its AST when source
bytes, tokens, parser nesting, AST nodes, or AST depth exceed the configured
maximum. The effective maximum for syntax nesting and AST depth SHALL be
the lower of `compile.max_expression_depth` and 127. A smaller configured
limit, including zero, SHALL remain effective. The default SHALL remain 64.
Expression parsing SHALL use explicit frames so host call stack use does
not grow with input nesting. A group, array, call or unary operator SHALL
add one nesting level. Binary operators SHALL contribute to tree depth
without consuming syntactic nesting. Groups SHALL NOT add AST nodes.
Parser changes SHALL preserve precedence, left associativity, function
validation and existing error locations.

#### Scenario: deeply grouped expression

- GIVEN an expression whose grouping exceeds the configured depth
- WHEN Rule JSON is compiled
- THEN construction fails with `ResourceLimitExceeded`
- AND the process does not recurse beyond the configured parser boundary

#### Scenario: long binary expression

- GIVEN a left-associative expression whose AST exceeds the configured node or
  depth maximum
- WHEN Rule JSON is compiled
- THEN construction fails with `ResourceLimitExceeded`

#### Scenario: expression inside an action template

- GIVEN an event or invoke template expression that exceeds a compilation limit
- WHEN Rule JSON is compiled
- THEN the same expression limits are enforced as for Pattern conditions

#### Scenario: A relaxed parser budget

- **WHEN** a host sets the depth to 1,202 and a condition wraps `true` in 1,200 pairs of parentheses
- **THEN** validation, direct compilation and cached compilation SHALL return `ResourceLimitExceeded` for `expression parser nesting` at the original field, with maximum 127 and attempted 128
- **AND** the failed definition SHALL NOT enter the cache

#### Scenario: Deep expressions without grouping

- **WHEN** a binary chain builds a tree of depth 128 with no parentheses under a depth setting above 127
- **THEN** compilation SHALL fail with `expression AST depth` at the original field

#### Scenario: Independent boundaries

- **WHEN** the configured depth is at least 127
- **THEN** 127 redundant groups around a single literal SHALL pass the nesting check
- **AND** 127 unary operators enclosing a literal SHALL pass nesting but fail tree depth
- **AND** calls and arrays SHALL count sibling items independently at the same depth
