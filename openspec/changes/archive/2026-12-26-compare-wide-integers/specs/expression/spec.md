## ADDED Requirements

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
