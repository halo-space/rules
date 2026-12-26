## ADDED Requirements

### Requirement: Definition byte checks preserve boundary diagnostics

Text admission SHALL enforce the caller's raw byte limit before cache access,
static evaluation or graph factories. The public JSON utility and rule compiler
SHALL retain their respective `JSON bytes` and `rule bytes` limit locations.
Flow SHALL retain `definition bytes` and the root path `$`. The attempted
size SHALL count all original bytes including whitespace.

#### Scenario: A padded rule has a warm cache entry

- **WHEN** a valid rule is cached and an equivalent padded text exceeds the same configured byte limit
- **THEN** cached compilation returns the same error as validation and direct compilation without changing the cache

#### Scenario: An invalid graph is too long

- **WHEN** the raw definition exceeds its limit and also fails decoding or graph validation
- **THEN** Flow returns the root byte error without calling a factory
