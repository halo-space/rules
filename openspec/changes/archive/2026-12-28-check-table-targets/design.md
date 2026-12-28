# Boundary

## Rule compiler

`Compiler::validate_target` checks one target against borrowed (name, mode) declarations. Only `Mode::One` binds a writable fact. Share the target parser with ordinary compilation, including expression limits, reserved names, optional access and index restrictions. Keep the parser and compiled steps private. The standalone check has no rule ID or action path. Full validation still owns binding uniqueness, field schemas, expression scope and action counts. Actual object and array contents are checked during execution.

## Table

Parse the complete header grammar and required columns first. Check assignments left to right with access to all pattern columns, including later declarations. Use the same compiler for the generated document. Do not manufacture rules or placeholder actions, spend output budgets for empty cells, or introduce a CSV-specific path parser.

Attach row 1 and the one-based source column to header errors in both modes. Preserve the compiler cause without inventing rule coordinates. Invalid value expressions and templates retain data-row positions and compacted action paths. Event and command names already have their non-empty check in the header grammar.
