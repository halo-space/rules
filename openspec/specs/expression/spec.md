# expression Specification

## Purpose

Define the safe expression grammar, AST evaluation semantics, built-in pure
functions, templates, and Fact-backed runtime scope.
## Requirements
### Requirement: expressions can parse field comparisons

The engine SHALL parse field path comparisons into an AST.

#### Scenario: numeric comparison

- GIVEN the expression `order.amount >= 10000`
- WHEN it is parsed
- THEN parsing succeeds

#### Scenario: string comparison

- GIVEN the expression `order.status == 'paid'`
- WHEN it is parsed
- THEN parsing succeeds

### Requirement: expressions can evaluate with JSON scope

The engine SHALL evaluate expressions against a JSON-backed scope.

#### Scenario: matching order

- GIVEN scope variable `order` with `{ "amount": 10000, "status": "paid" }`
- WHEN expression `order.amount >= 10000 && order.status == 'paid'` is evaluated
- THEN the result is `true`

#### Scenario: non-matching order

- GIVEN scope variable `order` with `{ "amount": 50, "status": "paid" }`
- WHEN expression `order.amount >= 10000 && order.status == 'paid'` is evaluated
- THEN the result is `false`

### Requirement: logical operators require booleans

The engine SHALL reject non-boolean operands for logical operators.

#### Scenario: invalid logical operand

- GIVEN expression `order.amount && true`
- WHEN it is evaluated
- THEN evaluation fails with `ExpressionEvaluation`

### Requirement: arithmetic is numeric and checked

The expression runtime SHALL evaluate numeric arithmetic without implicit type
conversion and SHALL reject overflow and division by zero.

#### Scenario: checked integer calculation

- GIVEN expression `(order.amount + order.fee) * 2`
- WHEN both fields are integers and the result is representable
- THEN evaluation returns an integer JSON number

#### Scenario: division by zero

- GIVEN expression `order.amount / 0`
- WHEN it is evaluated
- THEN evaluation fails with `ExpressionEvaluation`

### Requirement: membership uses arrays and strict equality

The expression runtime SHALL support `in` and `not in` with an array right
operand and strict element equality.

#### Scenario: value belongs to literal array

- GIVEN expression `user.level in ['vip', 'svip']`
- WHEN `user.level` is `vip`
- THEN evaluation returns `true`

### Requirement: built-in functions are pure

The expression runtime SHALL expose only the documented built-in string, list,
and date functions and SHALL NOT dispatch them through invocation commands.

#### Scenario: string function

- GIVEN expression `string.contains(user.name, 'risk')`
- WHEN it is evaluated
- THEN evaluation returns whether the substring is present

#### Scenario: unknown function

- GIVEN expression `host.call(user.id)`
- WHEN the rule is compiled
- THEN compilation fails before execution

### Requirement: date functions require explicit timestamps

Date functions SHALL parse RFC 3339 timestamps with explicit offsets.

#### Scenario: inclusive date range

- GIVEN expression `date.between(order.createdAt, start.value, end.value)`
- AND all arguments are valid RFC 3339 timestamps
- WHEN the value equals a boundary
- THEN evaluation returns `true`

### Requirement: composite equality preserves numeric semantics recursively

The expression evaluator SHALL compare numeric values inside arrays and objects
with the same exact numeric semantics used by top-level equality.

#### Scenario: integer and float inside an array

- GIVEN one array containing JSON integer `1`
- AND another array containing JSON float `1.0`
- WHEN the arrays are compared with `==`
- THEN the result is true

#### Scenario: large unequal nested numbers

- GIVEN nested composite values containing integers beyond exact f64 precision
- WHEN their corresponding numbers differ
- THEN equality returns false without rounding them into equality

### Requirement: arrays compare in order

Arrays SHALL be equal only when they have equal length and every corresponding
value is recursively equal.

#### Scenario: reversed elements

- GIVEN arrays containing the same values in different orders
- WHEN they are compared
- THEN equality returns false

### Requirement: objects compare by keys and recursive values

Objects SHALL be equal only when they have the same keys and every value under
the same key is recursively equal. Object insertion order SHALL NOT affect the
result.

#### Scenario: reordered object fields

- GIVEN two objects with the same fields in different source order
- AND corresponding nested numbers are equal under numeric semantics
- WHEN the objects are compared
- THEN equality returns true

### Requirement: nested equality remains strict by JSON type

The evaluator SHALL return `ExpressionEvaluation` when corresponding nested
values have different JSON types.

#### Scenario: nested number and string

- GIVEN corresponding object fields containing number `1` and string `"1"`
- WHEN the objects are compared
- THEN evaluation fails with `ExpressionEvaluation`

### Requirement: membership uses recursive composite equality

`in`, `not in`, and `list.contains` SHALL use the same recursive equality
contract for composite candidates.

#### Scenario: array member with mixed numeric representation

- GIVEN a collection containing `[1]`
- WHEN membership searches for `[1.0]`
- THEN membership returns true

### Requirement: runtime scopes borrow bound facts

Matcher and Executor SHALL add bound Facts to expression Scope by reference and
SHALL NOT clone complete Fact data merely to construct a Scope.

#### Scenario: Alpha evaluation of a large fact

- GIVEN a Fact with a large object in data
- WHEN an Alpha predicate reads one nested field
- THEN Scope borrows the Fact
- AND only the resolved expression value is cloned

### Requirement: borrowed fact paths preserve projection semantics

Fact-backed Scope paths SHALL preserve envelope, flattened data, explicit data,
missing-field, and invalid-traversal behavior from the owned projection.

#### Scenario: envelope and flattened fields

- GIVEN a bound order Fact
- WHEN expressions read `order.id`, `order.type`, and `order.amount`
- THEN the first two values come from the Fact envelope
- AND amount comes from Fact data

#### Scenario: explicit data path

- GIVEN Fact data containing fields named `id` and `type`
- WHEN expressions read `order.data.id` and `order.data.type`
- THEN the values come from business data rather than the envelope

#### Scenario: missing nested field

- GIVEN an object Fact without a requested field
- WHEN the field is read
- THEN the result is null

### Requirement: whole-root access preserves its value

A root-only Path backed by a Fact SHALL produce the same projected JSON object
as the previous runtime representation.

#### Scenario: whole binding in an action

- GIVEN an event payload expression `{{order}}`
- WHEN the action renders
- THEN the result contains flattened data plus envelope `id`, `type`, and
  canonical `data`

### Requirement: action sequencing remains visible

Executor SHALL create each action Scope from the current Context facts so later
actions observe earlier assign changes without retaining a borrow across fact
mutation.

#### Scenario: event after assign

- GIVEN assign updates `order.status`
- AND the next action emits `{{order.status}}`
- WHEN actions execute in order
- THEN the event contains the updated status

### Requirement: fact projection is not a matcher responsibility

Generic Fact path resolution and whole-root projection SHALL be owned by the
expression Scope/evaluator boundary and SHALL NOT be exported by Matcher.

#### Scenario: Executor expression evaluation

- GIVEN an Executor action with bound facts
- WHEN it creates a Scope
- THEN it uses the expression Scope Fact API
- AND it does not import a projection helper from Matcher

### Requirement: composite equality does not recurse on the process stack

The expression evaluator SHALL compare nested arrays and objects with explicit
heap-backed traversal while preserving recursive equality semantics.

#### Scenario: deeply nested equal arrays

- GIVEN two programmatically constructed JSON arrays nested thousands of levels
- WHEN they are compared for equality
- THEN evaluation completes without process-stack exhaustion
- AND the result is true

### Requirement: iterative equality preserves short-circuit order

The stack-safe implementation SHALL preserve left-to-right array comparison,
object key-set checks, and strict nested type errors.

#### Scenario: earlier unequal value precedes an invalid type pair

- GIVEN corresponding arrays whose first values are unequal
- AND whose later values have incompatible JSON types
- WHEN they are compared for equality
- THEN the result is false without evaluating the later invalid pair

### Requirement: Fact key access and presence agree

Quoted Fact keys SHALL use field semantics for reads and presence checks, including envelope fields. Safe indexing SHALL accept both `?[0]` and `?.[0]`.

#### Scenario: present nullable keys

- **WHEN** a Fact has a quoted business key with an explicit null
- **THEN** exists and is_null are true and is_missing is false

### Requirement: vars respect expression demand

Expressions SHALL resolve only accessed variables, including dependent vars and presence calls. Results SHALL be local to the current candidate or action.

#### Scenario: skipped division

- **WHEN** a false guard precedes a reference to a variable that would divide by zero
- **THEN** evaluation short-circuits without evaluating that variable
- **AND** ordered scan and indexed lookup agree

### Requirement: Local pure functions

A caller-owned compiler SHALL bind named pure callbacks with fixed arity. Only valid identifier paths SHALL be accepted. Duplicate and built-in names SHALL be rejected without replacement. Functions SHALL be resolved at compilation and remain isolated from other compilers and the default cache.

#### Scenario: Unknown or mismatched function

- **WHEN** an expression uses an unregistered name or wrong argument count
- **THEN** compilation fails with ExpressionParse at the expression source

#### Scenario: A callback fails

- **WHEN** a registered function returns an error
- **THEN** evaluation returns ExpressionEvaluation with the function name and source context

#### Scenario: Skipped expression

- **WHEN** a callback occurs only in an untaken branch or unused var
- **THEN** it is neither invoked nor charged

### Requirement: Exact integer literals

The compiler SHALL reject integer literals outside the interval from i64::MIN to u64::MAX before rounding. Division SHALL retain its floating result.

#### Scenario: Large neighbors

- **WHEN** adjacent integer literals exceed u64::MAX
- **THEN** compilation fails instead of producing an equality match

#### Scenario: Representable neighbors

- **WHEN** two distinct integers above 2^53 are representable
- **THEN** equality distinguishes them

### Requirement: Exact comparison of retained JSON integers

When the JSON input retains an integer token, numeric comparison SHALL
preserve every digit independently of signed or unsigned machine range.
Scalar equality, inequality, ordered comparison, nested equality, `in`,
`not in` and `list.contains` SHALL use the same numeric equivalence.
Decimal and exponent operands SHALL retain finite floating semantics.
Hosts choose JSON precision at decoding. The engine SHALL NOT change the
integer literal range or arithmetic contracts.

#### Scenario: Adjacent integers outside 64 bits

- **WHEN** the inputs retain integers 18446744073709551616 and 18446744073709551617
- **THEN** the first compares less than the second and neither equals the other
- **AND** an array holding only the second does not contain the first, including inside nested objects

#### Scenario: Beyond floating range

- **WHEN** two retained integers have 1,024 digits and differ only in their last digit
- **THEN** numeric equality and ordering distinguish them and reversing both signs reverses their order

#### Scenario: Mixed representation

- **WHEN** an integer is compared with an integral floating value
- **THEN** it matches only the exact integer represented by that float
- **AND** both signs of floating zero match integer zero

#### Scenario: Unsupported floating operand

- **WHEN** a decimal or exponent token cannot be evaluated as a finite float
- **THEN** reaching its numeric comparison returns ExpressionEvaluation
- **AND** a previous successful member comparison still short-circuits before that operand

### Requirement: Membership checks precede ordered comparison

Membership SHALL evaluate the left operand before the right and enforce
the complete value depth and byte limits on each reached operand before any
element comparison. Only a successful immutable array check under the same
scope limits MAY be reused. The comparison result SHALL NOT be reused.
Independent array and argument budgets and lazy variable evaluation retain
their original behavior.

#### Scenario: A first hit has an oversized tail

- **WHEN** the first element matches but a later element makes the list too deep or too large
- **THEN** the original limit error and its source are reported before membership succeeds

#### Scenario: Skipped work and strict membership

- **WHEN** an enclosing boolean operation skips membership
- **THEN** the skipped branch performs no read or validation
- **AND** when membership is reached, list construction finishes before ordered comparison stops at a match or a preceding comparison error

#### Scenario: Changed values or budgets

- **WHEN** a candidate supplies a different array at the same path or a shared plan runs under stricter limits
- **THEN** an earlier successful check cannot exempt the new operand or hide the new limit error

### Requirement: Direct variable aliases share one lazy result

A bare reference to a previously declared variable SHALL resolve to the
same lazy slot as its source, transitively. Distinct expressions SHALL have
independent slots. The engine SHALL retain the original variable declarations
for inspection, visibility checks, limit counting and diagnostics.

#### Scenario: A chain is read through different names

- **WHEN** a source invokes a host function and several aliases refer to it
- **THEN** reading the source and its aliases in one scope executes the function once
- **AND** a skipped chain performs no work and consumes no call budget

#### Scenario: An expression fails through an alias

- **WHEN** an alias is the first read of a failing variable
- **THEN** the first error still identifies the original failing declaration
- **AND** projections, argument arrays and constructed values keep their original checks

#### Scenario: A candidate or action changes

- **WHEN** an expression is used on another candidate or after an assignment
- **THEN** the new scope evaluates against current bindings without reusing previous results
- **AND** missing and null semantics and short-circuit order remain unchanged

### Requirement: Candidate switches release initialized variable results

A scope SHALL discard every initialized variable result before evaluating a
different candidate. It SHALL keep the original lazy evaluation order, first
error, budget charges and host function calls. Aliases SHALL share a single
source result only within the current scope and candidate.

#### Scenario: Read sets change between candidates

- **WHEN** a candidate reads a dependent variable and its alias, the next skips them and a later candidate reads them again
- **THEN** the later read evaluates against the current facts and prefix
- **AND** the skipped expressions perform no work or budget charges

#### Scenario: Evaluation stops on a failure

- **WHEN** a variable fails after another variable has been evaluated
- **THEN** the first failing declaration, calls and budget location are preserved
- **AND** the next execution has no cached result from the failed one

#### Scenario: A match short-circuits

- **WHEN** an exists or not pattern reaches a witness
- **THEN** later candidates remain unevaluated and a new prefix or action starts with independent variable results

### Requirement: Independent variables can borrow immutable JSON fields

Each reached variable source SHALL still be evaluated independently in
declaration scope. A checked field of an immutable fact or prepared payload
MAY be borrowed for the current candidate or action. A slot SHALL NOT retain
a reference to another slot's owned value. Changing candidates SHALL clear
borrowed and owned results alike. Public results SHALL remain owned.

#### Scenario: Aliases, projections and independent calls

- **WHEN** two variables read the same field, an alias references one, and two independent sources call a host function
- **THEN** every reached source observes the same input as before, the alias reuses its source and both reached host calls execute once in demand order
- **AND** short-circuited sources are never read or charged

#### Scenario: Candidate or action changes

- **WHEN** a later candidate has different fields or an assignment changes a prior field
- **THEN** its variable reads see the new data and no previous result
- **AND** a failed read retains the first failing source path and budget name

### Requirement: Borrowed builtin arguments

Read-only value builtins SHALL consume existing immutable JSON arguments
without deep copies while retaining owned temporaries through dispatch.
The evaluator SHALL keep the same order, argument accounting, type checks
and short circuits in static preparation and runtime evaluation.

#### Scenario: A large list is already available

- **WHEN** list.length or list.contains reads a list from a fact, payload or variable
- **THEN** collection borrows that list only within this evaluation
- **AND** each occurrence is charged at its full compact size even on a first-element hit

#### Scenario: Argument failures take precedence over type checks

- **WHEN** collecting the arguments of a read-only builtin
- **THEN** brackets and separators are reserved first and each argument is evaluated and charged left to right
- **AND** a failure stops later calls before dispatch or type checking
- **AND** successful collection preserves existing result bounds and comparison errors

#### Scenario: Temporary values and skipped calls

- **WHEN** an argument is computed or a later argument reads a lazy variable
- **THEN** earlier arguments remain valid through dispatch without leaking across candidates
- **AND** a skipped boolean branch performs no calls or argument charges

### Requirement: Borrowed pending operands

During static preparation and execution the evaluator SHALL keep already
evaluated immutable fields borrowed across nested array construction and
pending operands. It SHALL preserve left-to-right evaluation, host argument
order, single evaluation, full logical byte and depth checks, lazy variable
storage costs and original diagnostics when the pending limit admits a value.

#### Scenario: Deferred array in a call

- **WHEN** many calls suspend an array of one input field before reading a variable
- **THEN** the waiting arrays share the field, and the innermost reached type error retains its source path

#### Scenario: Skipped and completed expressions

- **WHEN** boolean short circuit skips an expression or a final operand completes a group
- **THEN** no pending charge is made for that skipped or immediately consumed value, and the host receives the same arguments in the same order

### Requirement: Bounded exact arithmetic on retained integers

The evaluator SHALL return exact integer JSON or report ExpressionEvaluation
for unary negation, addition, subtraction, multiplication and remainder on
integer tokens. With all operands between i64::MIN and u64::MAX,
the existing result range SHALL remain unchanged. When an operand falls
outside that interval the evaluator SHALL require the operands and result
to fit signed 128 bits. It SHALL apply these rules at each operation without
changing literal parsing, comparison, evaluation order or value budgets.

#### Scenario: Retained wide input

- **WHEN** a retained integer 18446744073709551617 is added to zero or negated
- **THEN** the result preserves its magnitude and has the requested sign
- **AND** consecutive integers remain distinguishable in the evaluated result

#### Scenario: Signed remainder

- **WHEN** integer operands have either sign and the divisor is nonzero
- **THEN** a nonzero remainder has the dividend's sign and is smaller in magnitude than the divisor
- **AND** i128::MIN modulo -1 returns zero

#### Scenario: Unsupported values

- **WHEN** a reached operation has an out-of-range integer, overflows its applicable range or takes a remainder by zero
- **THEN** execution reports ExpressionEvaluation at the original expression path
- **AND** a skipped branch raises no arithmetic error

### Requirement: Lossless integer admission to floating arithmetic

Division and operations with decimal or exponent operands SHALL keep their
finite floating semantics. Each retained integer operand SHALL fit signed
128 bits and be exactly representable as f64 before conversion. This check
SHALL NOT require exact representation of the floating result.

#### Scenario: Floating operations

- **WHEN** a decimal is combined with 18446744073709551616 or two integers are divided as 1 / 3
- **THEN** the result is a finite floating number
- **AND** combining 18446744073709551617 with a decimal or dividing it by one reports ExpressionEvaluation

#### Scenario: Division by zero

- **WHEN** the divisor is integer or floating zero of either sign
- **THEN** division reports division by zero before converting the dividend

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
