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
