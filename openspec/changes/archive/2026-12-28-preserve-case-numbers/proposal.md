# Preserve numbers in rule cases

## Why

The default case runner rounds JSON integers beyond the native integer range. Adjacent IDs in a rendered event can satisfy the wrong expectation, appear unchanged across versions and select the wrong branch during coverage. The CSV importer already preserves these numbers.

## What Changes

- Read rule text, facts, expected outputs and fixed responses in high-precision mode in the standalone case runner.
- Exercise all three commands with adjacent integers and verify the table-to-replay handoff.
- Keep the libraries' feature defaults, expression grammar, comparison algorithms and report format unchanged.

## Impact

- Affected specs: validation
- Affected code: tools/cases, standalone tool checks and documentation
- Affected users: hosts validating JSON rule artifacts and fixtures with the source tools
