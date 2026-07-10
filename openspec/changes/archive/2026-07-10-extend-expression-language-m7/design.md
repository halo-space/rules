# Design: Expression Language M7

## Grammar

Precedence from high to low:

```text
primary / call
unary: ! -
multiplicative: * / %
additive: + -
ordered comparison: > >= < <=
equality and membership: == != in not in
logical and: &&
logical or: ||
```

Array literals contain expressions. Object literals and indexing remain out of
scope.

## Numeric Semantics

- `+`, `-`, and `*` preserve integer representation when both operands are
  integers and fail on overflow.
- `/` returns a finite JSON floating-point number and fails on division by zero.
- `%` preserves integer representation for integer operands; otherwise it uses
  finite JSON floating-point semantics.
- Arithmetic requires numbers and never performs string concatenation or
  implicit conversion.
- Unary `-` fails when the value cannot be represented as a JSON number.

## Membership

The right operand of `in` and `not in` must be an array. Element equality uses
the same strict JSON type and numeric rules as `==`.

## Built-In Pure Functions

```text
string.contains(string, string) -> boolean
string.startsWith(string, string) -> boolean
string.endsWith(string, string) -> boolean
string.length(string) -> number
string.lower(string) -> string
string.upper(string) -> string
string.trim(string) -> string

list.contains(array, any) -> boolean
list.length(array) -> number

date.before(string, string) -> boolean
date.after(string, string) -> boolean
date.between(string, string, string) -> boolean
```

Date arguments must be RFC 3339 timestamps with an explicit offset. `between`
is inclusive. Unknown functions and invalid arity fail rule compilation;
invalid runtime argument types or timestamps return `ExpressionEvaluation`.

Functions are built into the expression runtime. They cannot access facts other
than through evaluated arguments, mutate values, perform I/O, or share the
`invoke` command path.

## Deferred

- Dynamic or host-provided functions.
- Higher-order `any`, `all`, `none`, and `count` functions.
- Object literals, indexing, safe navigation, and local lambda variables.
- Date arithmetic and implicit timezone handling.
