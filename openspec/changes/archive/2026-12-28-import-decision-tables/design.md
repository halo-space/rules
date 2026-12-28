# Decision table boundary

## Input

Use the order review, event and command patterns from the existing cases. No production workbook is bundled. An Excel or online sheet can export a single comma-separated UTF-8 sheet. Use a header row with named columns, ordered data rows, a mandatory id, optional rank and enabled, named variables, and one column per pattern or action. A condition cell contains the existing expression language or an explicit wildcard. Blank predicates are rejected to avoid accidentally enabling an entire rule. Blank actions are absent. A template cell uses a JSON object or a boolean switch.

## Ownership

The adapter handles CSV quoting, row widths, header roles, simple metadata conversion and mapping. Conditions, assignment values and template expressions keep their original language. The core compiler owns name resolution, disabled-rule validation and policy checks. The importer supplies no functions, evaluates no facts, and has no execution or dispatch stage. One row stays one rule even when disabled or actionless. Multi-hit selection and conflicts stay with the engine.

## Output and diagnostics

Emit only the compact, validated definition on stdout. The map command runs the same translation and validation, emitting a deterministic sidecar for that input. Keep one-based logical CSV rows including the header and one-based columns, plus the rule ID and zero-based Rule IR paths. An emitted cell owns its pattern, variable, metadata field or action subtree. An indexed error in an action template maps to the same cell. No extra fields enter Rule IR. Input and compile failures use stderr and a nonzero exit without a partial document.

## Resources

Bound input and compact output by the default rule definition byte limit. Read records incrementally from the bounded input. Limit width, record count and expanded output while constructing the document so repeated column labels cannot multiply unchecked across all rows. Accept quoted commas, newlines and doubled quotes. Reject malformed quotes and ambiguous rows. Reuse the engine JSON reader for template objects, including duplicate keys and numeric precision.

## Alternatives

A second evaluator could change selection or side effects. Combining several cells into one generated predicate would obscure error coordinates and introduce a new operator grammar. The first version uses one existing predicate per binding, with optional named variables for reusable expressions. XLSX, formula evaluation, ranges and overlap proofs stay outside this importer.
