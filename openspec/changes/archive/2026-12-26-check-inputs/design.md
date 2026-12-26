## Decisions

Vary nesting with a fixed seed. Pair each malformed fragment with a valid
control and compare public diagnostics, not parser-specific wording. Test
duplicate decoded keys while text still contains them. Check the 127-container
definition boundary with arrays and objects, including excessively deep owned
values that must be disposed of without recursively dropping the entire tree.

Keep syntax and number representation in the JSON decoder. Distinguish raw
JSON numbers from expressions, whose integer range and finite decimals must
hold under all four consumer feature combinations. Rule compilation retains
its own classification for repeated keys. Charge normalized bytes before
static functions and cache access. Reuse the same initial buffer admission
for Flow checks and actual runs without executing nodes or predicting fan-out.

## Verification

Exercise below, at and above measured byte costs, stable locations on rejection
and a successful reuse after failure. Run the suites as normal Cargo tests,
the feature matrix and isolated package checks. No random or fuzzing dependency.
