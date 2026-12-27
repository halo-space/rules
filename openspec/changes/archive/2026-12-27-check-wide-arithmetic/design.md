# Design

## Domain per operation

The existing evaluator checks types, order, short-circuiting and value
budgets. Keep those checks. Decode integer tokens with Number::as_i128.
Normal operands from i64::MIN through u64::MAX keep the same result range,
even if the host enables arbitrary precision. For a retained integer beyond
that range, permit the operation to return any signed 128-bit integer.
Each operator uses its current operands. Never widen the literal grammar.

Use checked integer addition, subtraction, multiplication and negation.
Remainder follows truncation towards zero and carries the dividend's sign.
The remainder by -1 is zero even for i128::MIN, without forming the quotient.
Reject a zero divisor and representational overflow.

## Floating boundary

A decimal or exponent operand selects finite f64 arithmetic. Division always
returns a float. Require every integer operand to be exactly representable
as f64 before conversion. Floating results can still round. Check the
division divisor first and reject either sign of zero. Preserve left-to-right
expression evaluation and the existing type errors.

## Scope and alternatives

Arithmetic is bounded by i128 so integer work does not introduce arbitrary
precision multiplication or a new unbounded allocation path. Greater integer
magnitudes still participate in exact comparisons and joins. Explicitly
reject them in arithmetic. Do not recover digits already lost by a host.
The private integer module owns checked integer operations and exact float
conversion. The outer dispatcher retains numeric type checks and floating
operations. Existing paths, budgets, and error envelopes carry failures.

## Verification

Reproduce the issue on the baseline. Test both signs, both divisor signs,
integer endpoints and zero, mixed decimals, exponents, short-circuiting,
stable ordinary overflow, and byte limits. Compare engine outputs with
independent integer calculations and check host feature combinations.
