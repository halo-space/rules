# error Specification

## Purpose
Define which layer supplies error context and how hosts read and transport rules and Flow diagnostics.
## Requirements
### Requirement: Errors have a stable serializable snapshot

Rules and Flow SHALL expose `Error::info()` returning an `error::Info` value
that serializes and deserializes with stable camel-case fields. Codes SHALL use
snake-case values. The rules snapshot SHALL preserve code, message, path,
ruleId and location. The Flow snapshot SHALL preserve code, message, node, step,
the nested rules source snapshot and join details.

#### Scenario: A rules error crosses a transport boundary

- **WHEN** a rules error is converted with `info()` and round-tripped through
  Serde
- **THEN** its code, message, ruleId, path and phase/location remain unchanged

#### Scenario: A Flow error preserves optional context

- **WHEN** a Flow error is converted with `info()` and round-tripped through
  Serde
- **THEN** node, step, source and join fields retain their presence and values

### Requirement: Error snapshots do not add retry behavior

`error::Info` SHALL contain diagnostic data only. It SHALL NOT retry work,
persist messages, generate idempotency keys or infer a host recovery policy.

#### Scenario: A component error is serialized

- **WHEN** a component returns `ComponentExecution`
- **THEN** its snapshot contains no fabricated source and the host decides
  whether a new attempt is safe

### Requirement: Error ownership and code access

Each Error and error::Info SHALL return its crate's copyable error::Code by value. A custom rule input SHALL be able to report its own source path. Only the engine SHALL attach phase and rule identity to a live rule error. Serialization, typed nested causes and separate source and limit paths SHALL be preserved.

#### Scenario: A host rejects invalid input

- **WHEN** an implementation of fact::Input rejects a field with an explicit path
- **THEN** the engine attributes the fact phase, preserves that path and does not assign a rule

#### Scenario: A rule fails inside a Flow node

- **WHEN** a consumer reads both live errors and both snapshots
- **THEN** the outer and nested code values agree with their respective snapshots without borrowing or cloning codes

### Requirement: Definition errors retain their original field paths

For the same normalized definition, text and owned JSON inputs SHALL report
the same source path. Paths SHALL use the JSON field names, zero-based array
indexes and JSON-quoted brackets for keys that would be ambiguous. Errors
without a more specific JSON location SHALL use `$` for the document root.

#### Scenario: A typed rule or nested action field fails

- **WHEN** a rule contains an invalid rank, a malformed pattern or a missing required action field
- **THEN** the rules error and its snapshot SHALL retain the original field path and compile location, including the original indexes of disabled rules

#### Scenario: A Flow definition fails

- **WHEN** a definition has an invalid node, edge, join source or registration
- **THEN** both `Error::path()` and `error::Info::path()` SHALL identify the failing field or element without inventing an execution step
- **AND** the Flow snapshot SHALL preserve that path through JSON serialization and deserialization

#### Scenario: A decision node contains a malformed rule

- **WHEN** a rule inside a decision configuration fails compilation at `rules[0].rank`
- **THEN** the Flow path SHALL include the node index, `config.rules` and that rule path
- **AND** the original rule source SHALL keep its own relative path and phase

#### Scenario: A failure has no definition field

- **WHEN** a component fails during execution
- **THEN** Flow SHALL preserve node, step and any typed cause without assigning a definition path or changing the execution snapshot shape

#### Scenario: Several action fields are invalid

- **WHEN** a tagged action has more than one invalid field
- **THEN** tag selection SHALL preserve normalized field order so all supported JSON feature combinations report the same first field

#### Scenario: A collection count exceeds its compile limit

- **WHEN** a rule or Flow array exceeds a configured item count
- **THEN** the source path SHALL identify the first excess item in declaration order while preserving the original resource limit diagnostic

### Requirement: Decision input paths survive transport

Flow SHALL use its existing optional `path` for a failure located in the
current decision input. `Error::path()`, `error::Info::path()` and the JSON
snapshot SHALL preserve the same `payload`-rooted path, node and one-based
step. Runtime input paths SHALL be distinct from graph definition paths.
The host SHALL NOT need to parse diagnostic text to recover a position.

#### Scenario: Decision input crosses a process boundary

- **WHEN** a missing field in the second Fact is reported at a downstream decision node
- **THEN** serializing and deserializing the Flow snapshot preserves `payload[1].id`, the executing node and its step with no rule cause

#### Scenario: The engine rejects a fact

- **WHEN** a rule input error identifies `facts[1].data` or `facts[1].id`
- **THEN** Flow returns ComponentExecution with the corresponding `payload[1].data` or `payload[1].id` path
- **AND** the typed rule cause and nested snapshot preserve the original code, path and phase

#### Scenario: The fact budget is exceeded

- **WHEN** the engine receives more facts than allowed
- **THEN** the rule input path SHALL identify the first excess fact while the limit location retains the name `facts`
- **AND** a decision node SHALL project this index to its own payload path without changing the limit cause

#### Scenario: An error has no input location

- **WHEN** a rule condition or action fails without an input path
- **THEN** the Flow snapshot omits `path` and preserves the nested rule diagnostic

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

### Requirement: Error snapshot objects use closed field sets

Rules and Flow error snapshots SHALL accept only named JSON objects with declared fields and SHALL reject unknown and duplicate names, including in rule locations, nested rule sources, join records and join input details. The unversioned snapshot SHALL treat unsupported additions and spelling mistakes identically. The host MAY wrap the snapshot with separate version or extension fields. Readers MUST support a new framework field before producers send it.

#### Scenario: An optional field is misspelled

- **WHEN** a sender supplies `ruleID`, `sourcee` or an undeclared addition instead of or alongside a known key
- **THEN** decoding fails at the unknown field even if the remaining record would be valid

#### Scenario: A source contains an invalid location

- **WHEN** a Flow snapshot contains an unknown key inside `source.location`
- **THEN** a path-aware reader identifies the nested offending key and does not drop the rule source

#### Scenario: Join details arrive in either order

- **WHEN** a join record contains `type` and `data` in either order
- **THEN** the input variant requires a named node and step object and the missing variant requires an ordered array of node names
- **AND** extra fields, incorrect shapes and invalid elements fail with nested diagnostics

#### Scenario: An older sender omits optional context

- **WHEN** a snapshot omits optional fields such as the Flow path or supplies null for them
- **THEN** it remains readable and serialization preserves the existing field order, null and omission conventions
- **AND** valid Flow snapshots retain the node, step, outer path, rule source, rule path and phase-specific location independently

### Requirement: Fact admission bounds identity display before formatting

Built-in errors for non-object Fact data and duplicate identities SHALL display an identity field unchanged through 64 UTF-8 bytes and use `<omitted>` for a longer field. The formatter SHALL apply this independently to each displayed type and ID before copying any of that field into the diagnostic. It SHALL NOT shorten identities used in validation, matching or successful results.

#### Scenario: Shape, duplicate and input bytes compete

- **WHEN** a later fact repeats an identity and has non-object data while the byte budget is exhausted
- **THEN** the existing InvalidFact at the original facts index and data field wins and still names the actual JSON kind
- **AND** after the shape is corrected DuplicateFactId points to that index and id field before byte checks

#### Scenario: Two long identities have a common prefix

- **WHEN** distinct facts have types or IDs that differ only past the display boundary
- **THEN** duplicate detection still compares the full pair and charges the complete input on admission
- **AND** the existing fact count and shape checks keep their priority

#### Scenario: Bounded errors cross a process boundary

- **WHEN** a decision node wraps an oversized identity error
- **THEN** both the Flow diagnostic and nested rule source use bounded identity display
- **AND** direct and batched preflight, execution and snapshots preserve the rule code, phase, original fact path and corresponding Flow payload index
