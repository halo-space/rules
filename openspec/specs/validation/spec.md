# validation Specification

## Purpose

Define strict Canonical Rule IR, Fact, reference, template, and deterministic
diagnostic validation requirements.
## Requirements
### Requirement: invalid conditions cannot become unconditional

The compiler SHALL reject unknown rule fields and missing or empty `when`
arrays.

#### Scenario: misspelled when

- GIVEN a rule containing `whne` instead of `when`
- WHEN `Engine::build` is called
- THEN compilation fails with `InvalidSchema`

### Requirement: expression references are validated

The compiler SHALL reject references that are not visible at the expression
location.

#### Scenario: reference to later pattern

- GIVEN the first pattern references a binding introduced by the second pattern
- WHEN `Engine::build` is called
- THEN compilation fails with `UnknownPatternReference`

### Requirement: quantified patterns have explicit semantics

The matcher SHALL support `one`, `exists`, and `not` mode.

#### Scenario: exists with multiple candidates

- GIVEN multiple facts satisfy an `exists` pattern
- WHEN the engine executes
- THEN the preceding binding set produces one hit

#### Scenario: not without a candidate

- GIVEN no fact satisfies a `not` pattern
- WHEN the engine executes
- THEN the preceding binding set remains matched

### Requirement: action templates compile eagerly

The compiler SHALL parse and validate event payload and invoke args templates
while building the Plan.

#### Scenario: malformed event template

- GIVEN an event payload with an unterminated expression
- WHEN `Engine::build` is called
- THEN compilation fails before execution

### Requirement: facts use a strict envelope

The runtime SHALL reject facts with empty identity fields or non-object data.

#### Scenario: scalar fact data

- GIVEN a fact whose data is a number
- WHEN `Engine::execute` is called
- THEN execution fails with `InvalidFact`

### Requirement: numeric comparison preserves integer precision

The expression runtime SHALL compare integer and floating-point JSON numbers
without first converting the integer operand to `f64`.

#### Scenario: integer above exact f64 range

- GIVEN integer `9007199254740993`
- AND floating-point number `9007199254740992.0`
- WHEN the values are compared for equality
- THEN they are not equal

### Requirement: equality rejects different JSON types

The expression runtime SHALL reject equality comparison between different JSON
types rather than applying implicit conversion.

#### Scenario: number compared with string

- GIVEN number `1` and string `"1"`
- WHEN the values are compared for equality
- THEN execution fails with `ExpressionEvaluation`

### Requirement: expression reference errors follow source order

Compiler validation SHALL inspect unique expression binding roots in the order
of their first occurrence in the expression AST and SHALL report the first
invalid root deterministically.

#### Scenario: two invalid pattern roots

- GIVEN a Pattern expression `z.value == a.value`
- AND neither `z` nor `a` is an allowed binding
- WHEN the Rule is compiled repeatedly
- THEN every compilation reports `z` as the unknown reference

#### Scenario: repeated invalid root

- GIVEN `z.left == z.right || a.value == 1`
- WHEN references are inspected
- THEN `z` appears once before `a`

### Requirement: reference ordering does not change classification

Alpha/Join classification SHALL depend on whether an expression references an
exposed binding and SHALL NOT depend on reference container iteration order.

#### Scenario: current and previous roots

- GIVEN a predicate that first references the current binding and later a
  previous binding
- WHEN it is classified
- THEN it is classified as Join regardless of reference order

### Requirement: duplicate JSON object keys are rejected

The Rule IR loader SHALL reject repeated keys in every JSON object before an
earlier value can be overwritten.

#### Scenario: duplicate rule-set id

- GIVEN Rule JSON containing two top-level `id` members
- WHEN `Engine::build` is called
- THEN construction fails with `InvalidSchema`

#### Scenario: duplicate nested Action field

- GIVEN an Action object containing the same field twice
- WHEN `Engine::build` is called
- THEN construction fails with `InvalidSchema`

### Requirement: Pattern bindings follow expression identifier syntax

The compiler SHALL accept Pattern bindings only when they are valid expression
identifiers and are not reserved keywords.

#### Scenario: punctuation in a binding

- GIVEN a Pattern with binding `order-item`
- WHEN `Engine::build` is called
- THEN construction fails with `InvalidSchema`

#### Scenario: reserved binding

- GIVEN a Pattern with binding `true`
- WHEN `Engine::build` is called
- THEN construction fails with `InvalidSchema`

### Requirement: unmatched template closing delimiters are rejected

The compiler SHALL reject an unmatched `}}` in any literal template segment.

#### Scenario: stray delimiter before interpolation

- GIVEN template text `invalid }} {{order.id}}`
- WHEN the Rule is compiled
- THEN construction fails with `InvalidSchema`
- AND the error identifies the active rule

### Requirement: optional typed fields reject explicit null

Canonical Rule IR fields whose declared type does not include null SHALL reject
an explicit JSON null even when the property itself is optional.

#### Scenario: null rule-set mode

- GIVEN a RuleSet containing `"mode": null`
- WHEN `Engine::build` is called
- THEN construction fails with `InvalidSchema`

#### Scenario: null rule enabled flag

- GIVEN a Rule containing `"enabled": null`
- WHEN `Engine::build` is called
- THEN construction fails with `InvalidSchema`

#### Scenario: null pattern condition

- GIVEN a Pattern containing `"where": null`
- WHEN `Engine::build` is called
- THEN construction fails with `InvalidSchema`
- AND the error identifies the active rule

#### Scenario: null action object

- GIVEN an event with `"payload": null` or invoke with `"args": null`
- WHEN `Engine::build` is called
- THEN construction fails with `InvalidSchema`
- AND the error identifies the active rule

### Requirement: omitted optional fields retain defaults

Omitting an optional field SHALL continue to select its documented default or
absence state.

#### Scenario: omitted execution options

- GIVEN a valid RuleSet omitting mode, hit policy, rule enabled, and Pattern
  mode
- WHEN `Engine::build` is called
- THEN construction succeeds with the existing defaults

### Requirement: explicitly nullable groups remain nullable

Fields whose Canonical Rule IR type explicitly includes null SHALL continue to
accept null.

#### Scenario: null reserved groups

- GIVEN a Rule with null `agendaGroup` and null `activationGroup`
- WHEN `Engine::build` is called
- THEN construction succeeds
- AND no unsupported group behavior is enabled

### Requirement: Feature-independent JSON definitions

The JSON decoder SHALL retain numeric types and reject duplicate decoded keys under serde_json default, preserve_order, arbitrary_precision and combined features. Compilers SHALL process definition object keys in deterministic sorted order.

#### Scenario: Decimal input

- **WHEN** a consumer enables arbitrary_precision
- **THEN** standalone and nested decimals remain JSON numbers

#### Scenario: Reordered template

- **WHEN** a consumer enables preserve_order and loads equivalent definitions in different object orders
- **THEN** cached and direct compilation produce identical decisions and first errors

### Requirement: Normalized structured inputs

Owned JSON definitions SHALL preserve array order, sort object keys recursively and respect the text decoder's default container nesting limit. Text definitions SHALL still reject duplicate decoded keys. Callers SHALL be informed that duplicates cannot be recovered from an existing value.

#### Scenario: Key order with preserve_order enabled

- **WHEN** equivalent rule and flow values have different object key order
- **THEN** their results and first validation errors agree with compact text input

### Requirement: Borrowed compiler names

Conditions, variables, assignment expressions and templates SHALL resolve names against shared immutable payload declarations and local scopes without copying the payload set per rule, pattern or action.

#### Scenario: Temporarily visible binding

- **WHEN** a variable depends on an exists or not binding
- **THEN** its use in that binding's condition is allowed and a later invalid reference reports the original source location

### Requirement: Nested template diagnostics

Event payload and invoke argument errors SHALL retain the input rule, action, field, nested object keys and array positions in compilation and rendering. Quoted keys SHALL be unambiguous. Budget names and more specific variable locations SHALL be preserved.

#### Scenario: Nested expression fails

- **WHEN** a template expression at detail[0].price fails in the first rule and first event action
- **THEN** the source is rules[0].then[0].payload.detail[0].price with the original phase and code

#### Scenario: Expression compilation exceeds a budget

- **WHEN** expression bytes, tokens, parser depth or AST limits are exceeded
- **THEN** the structured limit location preserves the budget name and the input path independently identifies the affected expression

### Requirement: Three-part versions

Every published workspace package SHALL use a version in `major.minor.patch` form. Release documentation and package metadata SHALL use the same three-part form.

#### Scenario: Package metadata is checked

- **WHEN** package manifests are inspected
- **THEN** their versions parse as three numeric components

### Requirement: Minimum Rust covers the workspace

CI SHALL run all workspace targets with all features on the highest declared
minimum Rust version after the independent consumer checks.

#### Scenario: Internal code regresses on MSRV

- **WHEN** a test, example, benchmark, or library target no longer compiles or
  passes on the declared minimum Rust version
- **THEN** the minimum-version CI job fails before the change can merge

### Requirement: Published packages pass the consumer contract

Release CI SHALL run the consumer integration tests in a temporary project that
uses exact crates.io versions of both published packages and no path patches.

#### Scenario: A published API or wire field regresses

- **WHEN** the public surface, serialized decision fields, or Flow error chain
  no longer matches the consumer tests
- **THEN** the registry contract job fails independently of workspace path
  dependencies

### Requirement: Structured definitions can be validated without an Engine

Compiler::validate SHALL check text or owned JSON definitions including static payloads and disabled rules with the same limits, functions and first error as Compiler::compile. Validation SHALL NOT consult or update a cache.

#### Scenario: A host validates an owned definition

- **WHEN** a caller validates a correct definition
- **THEN** no engine is required or returned

#### Scenario: A structured definition exceeds a limit

- **WHEN** a value exceeds the configured rule byte or compilation limit
- **THEN** validation returns the same resource error as owned-value compilation

### Requirement: Reproducible hostile input coverage

The project SHALL exercise malformed JSON, escaped duplicate keys, mixed
container depths, large numbers and resource limits with deterministic offline
inputs. The suite SHALL check successful neighbors, error codes and known
source locations and SHALL fail on unexpected panics.

#### Scenario: Invalid input across compiler paths

- **WHEN** the same invalid definition is validated, compiled and submitted with a cache
- **THEN** the first diagnostic agrees and no failed plan enters the cache

#### Scenario: Decimal outside the evaluator range

- **WHEN** an expression contains a decimal literal without a finite floating point representation
- **THEN** compilation fails with ExpressionParse at the expression path even when arbitrary precision JSON is enabled
- **AND** raw JSON values retain the host's number representation

### Requirement: Rule definitions require named records

The compiler SHALL require a JSON object at the definition root and for each entry of `payloads`, `rules`, `vars`, `when` and `then`. It SHALL reject a positional array even when all values match Rust field order. This check SHALL precede static payload evaluation and SHALL NOT restrict arrays in business values.

#### Scenario: Invalid rule record

- **WHEN** the root or any record is a non-object
- **THEN** compilation and validation fail with `InvalidSchema` at `$` or the exact record path in the compile phase
- **AND** text, owned values, cached compilation and serialized errors preserve that path and the enclosing named rule ID when available
- **AND** no failed plan is cached

#### Scenario: Disabled rule with a positional pattern

- **WHEN** a disabled rule contains an array in place of its second pattern
- **THEN** the error identifies `rules[i].when[1]` using the original rule index and no positional field suffix

#### Scenario: Nested business arrays

- **WHEN** a valid declaration contains an array as its value or a template contains nested arrays
- **THEN** those values retain their existing semantics
- **AND** an unknown tag in an action object still reports the action type field

### Requirement: Definition consumers retain opaque JSON data

Rule compilation and Flow construction SHALL preserve the type and content of JSON data in declarations, templates, node configuration and embedded rules after normalization. They SHALL NOT reinterpret an object based on a special member name.

#### Scenario: Cached rule uses a literal key

- **WHEN** text, differently ordered text and a structured definition contain the same literal object
- **THEN** direct and cached execution return the same object and use one normalized cache entry
- **AND** replacing the object with the corresponding numeric token produces a distinct entry and result

#### Scenario: A Flow passes configuration to a factory

- **WHEN** a component config contains a literal number-like object or an inline rule uses such an object
- **THEN** the component or embedded rule receives the intact object for both text and value inputs
- **AND** the original schema diagnostics for invalid fields are preserved

### Requirement: Optional host fields

Compiler SHALL accept per-fact-type field declarations for static checking
through validate, compile and compile_cached. Unconfigured definitions and
execution SHALL preserve dynamic behavior. The check SHALL NOT invoke host
functions or retain declarations in an engine.

#### Scenario: Closed, optional and open data

- **WHEN** a rule uses a misspelled field on a closed declared object, including in a presence test or safe access
- **THEN** compilation fails at the original expression with the rule id and offending path
- **AND** declared optional fields, unlisted fact types and extra keys of open objects remain usable

#### Scenario: Array items, aliases and identity

- **WHEN** a path uses an array index, quoted key or variable alias
- **THEN** the checker follows its declared shape, distinguishes identity from data and checks traversal kinds without assuming a particular array length

#### Scenario: Known conflicts

- **WHEN** an applicable rule contains incompatible known operands, a non-boolean predicate, a wrong builtin argument or an incompatible assignment
- **THEN** the compiler reports a compile error on the variable, condition, target, value or nested template field
- **AND** it checks disabled rules and untaken expressions without inferring a custom function's result

#### Scenario: No declarations

- **WHEN** no field list was supplied
- **THEN** unknown nested keys, missing and null semantics, short circuits, host calls, error phases and execution remain unchanged

### Requirement: Host-side rule cases

The independent rule case runner SHALL use public compiler and engine APIs.
It SHALL accept bounded named fixtures, use only explicitly configured pure
stubs for custom functions, and never dispatch events or commands.

#### Scenario: Selected outputs

- **WHEN** cases are provided for the same definition
- **THEN** the runner compiles once and executes each runtime case on independent facts
- **AND** it compares each requested matched, updates, events and commands array in order, including duplicates, bindings and nested JSON values
- **AND** omitted channels are ignored and explicit empty arrays require no output

#### Scenario: Expected failure

- **WHEN** a case expects an error
- **THEN** stage and code must match, together with any specified rule, phase and path
- **AND** compilation cannot satisfy an expected runtime failure or vice versa
- **AND** invalid fixtures or stubs fail setup before any case can pass

#### Scenario: Actionable failures

- **WHEN** an assertion fails
- **THEN** the report identifies the case, responsible rule when available, first difference path and bounded expected and actual previews
- **AND** remaining cases run and the exit status distinguishes mismatches from setup failures

### Requirement: Frozen rule comparisons

The host runner SHALL compare two rule definitions against the same ordered
facts and fixed function responses without delivering side effects. It SHALL
compile each version once and run each compiled plan once per input.

#### Scenario: Different decisions

- **WHEN** rules change matching, policy selection, cross-kind action order, rendered output or final facts
- **THEN** the named case identifies additions, removals and changes with paths and bounded previews
- **AND** identical behavior with different version labels alone is unchanged

#### Scenario: Different failures

- **WHEN** either version fails compilation or execution
- **THEN** the report distinguishes failures by stage and structured diagnostics, keeps comparable completed observations and never invents a partial decision
- **AND** the runner continues with remaining inputs and distinguishes differences from tool errors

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

### Requirement: Host-side decision table import

An independent host tool SHALL convert a bounded UTF-8 CSV sheet into the existing Rule JSON format and validate it using the public rule compiler. It SHALL NOT run rules, invoke host code, dispatch actions or add table-only fields to the definition.

#### Scenario: Preserve the authored order

- **WHEN** the input includes ranks, ties, disabled rows, multiple patterns, or empty action cells
- **THEN** each row produces one rule in source order and each emitted variable, pattern and action keeps its relative column order
- **AND** empty action cells consume no action index, an explicit wildcard retains its fact binding, and a blank predicate is rejected

#### Scenario: Equivalent execution

- **WHEN** the same facts are executed with imported and equivalent handwritten rules
- **THEN** all, first, priority and unique preserve matching, selection, updates, event and command order and policy failures
- **AND** actions observe earlier updates exactly as in the ordinary rule engine

#### Scenario: Forward and reverse source locations

- **WHEN** a host requests the map for a valid input
- **THEN** the tool returns headers, one-based logical record and column numbers, rule IDs and zero-based generated paths separate from the rules
- **AND** a nested expression or template error retains the compiler diagnostic and resolves to its originating cell even after omitted actions or disabled rows

#### Scenario: Fail before publishing output

- **WHEN** CSV structure, metadata, a template, the generated definition or a resource limit is invalid
- **THEN** the tool exits with a diagnostic, including available coordinates, and no partial definition or map
- **AND** input and expanded output are bounded independently

### Requirement: Exact JSON integers in case files

The standalone case runner SHALL preserve JSON integer digits beyond the native integer range when reading rule definitions, facts, fixed stub responses and expectations. All commands SHALL use the same numeric mode as the standalone table importer. This MUST NOT change the default features of the two libraries.

#### Scenario: Distinct output identifiers

- **WHEN** an expected event contains `18446744073709551617` and the actual value is `18446744073709551616`
- **THEN** the assertion fails with the original nested field path and distinct value previews
- **AND** replaying versions differing only by those values reports a change and exits with status 1

#### Scenario: Facts and stubs reach the engine intact

- **WHEN** an order value is exactly one above a fixed integer threshold beyond `u64::MAX`
- **THEN** the greater-than condition matches in the case and coverage runners
- **AND** an equal value does not satisfy that condition

#### Scenario: Identical output and literal keys

- **WHEN** the imported rule and a hand-written rule emit the same large integer and an object with a literal `$serde_json::private::Number` key
- **THEN** replay succeeds without differences
- **AND** a numeric value remains distinct from a quoted string and from the object

### Requirement: Bounded assertion and comparison reports

The standalone case runner SHALL bound retained report data independently of engine budgets and fixture limits. It SHALL retain only a bounded staging buffer in memory and move large reports into automatically removed temporary storage. The compact UTF-8 `cases` array SHALL be limited to 32 MiB, including brackets, separators, escaped strings, summaries and all retained details.

#### Scenario: A complete report fits

- **WHEN** the encoded cases array fits, including an exact fit, even if the one MiB memory threshold is crossed
- **THEN** the runner emits the same ordered report and exit status as before, including original rule IDs, paths, previews and per-channel truncation indicators
- **AND** the runner does not keep an in-memory history of completed cases or a list of owned strings for every comparison detail

#### Scenario: An array crosses the limit

- **WHEN** the first byte over the allowance occurs in a case
- **THEN** the runner stops retaining further report data, still grades each remaining case once, and counts all failures or changed cases, including later ones
- **AND** it exits 2 with no JSON on stdout and a bounded diagnostic identifying the first crossing case, actual and allowed array bytes, final totals and a way to obtain complete details
- **AND** even a suite with no differences cannot be reported as passed when its report is incomplete

#### Scenario: Temporary storage is unavailable

- **WHEN** temporary storage cannot be created or written while collecting a report
- **THEN** the runner reports a tool failure with the I/O cause, no partial stdout and exit status 2
- **AND** normal small reports do not require a temporary file

### Requirement: Nested array assignments with declared fields

For rules with applicable host field declarations, the compiler SHALL follow known array item types through nested assignment literals, variable aliases and indexed references. It SHALL inspect the same stored list at most once at each target depth per assignment.

#### Scenario: Known incompatible inner type

- **WHEN** a field expects arrays of numbers and a literal or aliased row contains an inferred string item type
- **THEN** compilation rejects the first known incompatible row in declaration order with `InvalidSchema`, the source rule ID and the original `rules[i].then[j].value` path in the compile phase
- **AND** invalid assignment targets and existing validation errors within the source expression still take precedence

#### Scenario: Incomplete evidence

- **WHEN** an array contains an empty row, a row with no common item kind, or an unknown result type
- **THEN** the checker does not assume unknown item types, lengths or host return values
- **AND** it still checks other independently typed rows and any known array dimensions

#### Scenario: No relevant declarations

- **WHEN** the host provides no field declarations for the rule
- **THEN** assignment compilation and execution retain dynamic behavior, including the order and number of host calls

### Requirement: Validate assignment headers before importing data rows

The table importer SHALL validate every assignment target in source column order after parsing the complete header and before processing any data row. The rule compiler SHALL provide standalone target validation sharing the normal writable path grammar and compile limits.

#### Scenario: An invalid declaration has no generated action

- **WHEN** an assignment target is malformed, read-only, optional, unbound, bound only by exists or not, or exceeds its expression budget
- **THEN** both rule and map output fail with no partial output, row 1 and the original one-based column, even when the cells are blank
- **AND** the error retains the compiler cause without a synthetic rule ID or generated action path

#### Scenario: Valid declarations and compacted action indices

- **WHEN** a target refers to a later one-mode binding or action columns repeat
- **THEN** valid empty cells produce no action, consume no action count and keep their original header positions
- **AND** emitted actions and map cells retain source order and invalid value expressions point to the original data cell and generated value path

#### Scenario: Standalone checks have no data or rule context

- **WHEN** a host checks one target against named fact modes
- **THEN** only one-mode bindings can be written, the path must identify a writable business field and no rule is executed
- **AND** declaration uniqueness, schema-specific fields, value expressions and action counts remain the responsibility of full rule validation

### Requirement: Compact replay identity

The host comparison runner SHALL reuse rule binding names and shared prefixes of input indices without changing the identity of any match, the callback sequence or the number of rule executions.

#### Scenario: Equivalent layouts and changing input indices

- **WHEN** the same rule ID and binding name to input index mapping occur with different declaration orders, iterator orders or storage layouts
- **THEN** the comparison treats them as the same identity, serializes bindings in ascending name order and aligns equal occurrences in observation order
- **AND** a changed name or input index remains detectable even when the prefix is shared
- **AND** each compiled side executes once per input, preserving selection and completed action order

#### Scenario: Independent logical budgets

- **WHEN** matching or selection captures shared rows on either side of a comparison
- **THEN** each batch accepts exactly 1,000,000 logical entries and counts every repeated prefix in full
- **AND** the next entry fails that comparison with the case and side, exit status 2 and no partial report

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
