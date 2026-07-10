# Change: Stabilize Expression Reference Errors

## Why

Expression binding references are collected in a randomized `HashSet`. When an
expression contains multiple invalid roots, compilation reports whichever set
entry happens to be iterated first. Identical Rule JSON can therefore produce a
different first error across processes, which weakens diagnostics and tests.

## What Changes

- Collect unique binding roots in first source-occurrence order.
- Validate references in that stable order.
- Keep Alpha/Join classification based on the same ordered references.
- Add regression tests for multiple invalid roots and duplicate references.

## Impact

- Affected code: expression reference inspection and compiler validation.
- Error codes and accepted Rule IR remain unchanged.
- The first reported invalid reference becomes deterministic and source-oriented.
