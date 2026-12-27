## ADDED Requirements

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
