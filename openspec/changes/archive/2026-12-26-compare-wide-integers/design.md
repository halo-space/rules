## Numeric identity

Centralize numeric classification, comparison and lookup identity in
`expression::number`. Arithmetic keeps its existing checked integer domain,
result limits and floating operations in its own module.

Use an inline integer for the common case. For a retained JSON integer
outside that range compare its sign, digit count and digits. No conversion
to floating point or expansion by input exponents is required. Finite
floating operands retain their binary value. Integral floats share an
identity with the exact integer they represent, including signed zero.
A non-integral float has magnitude below 2^52. Its integral part can be
compared with an integer without rounding the integer. Preserve errors for
decimal or exponent values unavailable as finite floats.

## Lookup

Check the original operand budget before deriving its key. Unavailable
keys still decline indexing, leaving ordered evaluation to decide whether
the operand is reached. The index remains a hint. Matching still evaluates
the original predicate and charges visits in input order.

## Host boundary

Keep the existing host-selected serde_json features. Callers that need
integer precision outside i64/u64 must retain the digits during decoding.
An already rounded floating input carries no record of the discarded digits.
This work does not add arbitrary precision arithmetic or decimal semantics.

## Validation

Compare indexed and scanned results, bucket visits, scalar and composite
membership, signed extremes, values beyond finite f64, mixed representation,
budget errors, invalid exponent short-circuiting and repeated execution.
Use an independent consumer so Cargo unifies the host precision feature.
