# Check wide arithmetic

## Why

The evaluator currently reads an integer outside the ordinary JSON integer
range as a float. With preserved digits, adding zero to 18446744073709551617
changes its value and its remainder by two becomes zero. Exact comparison
then disagrees with arithmetic on the same fact.

## What changes

- Evaluate retained integer operands exactly through the signed 128-bit
  boundary. Preserve the existing overflow checks on ordinary operands.
- Reject unsupported integers and lossy conversions into floating operations.
- Document the sign, remainder, overflow, and floating boundaries and test
  rule execution and external consumers. No new API or dependency is needed.
