# Require named Flow completion fields

## Why

The completion decoder accepts positional records and discards fields that do
not belong to the selected variant. Delayed route validation also loses the
route path and source position in a nested output.

## What changes

- Accept only the fields emitted by each completion variant, in any order.
- Read each route directly at its field and keep path-aware diagnostics.
- Preserve direct message decoding, valid output bytes and output accounting.

## Impact

Consumers must use named completion objects. Extra fields and positional forms
will fail. Public Rust types, the outer Output, Flow variables, scheduling and
business message data stay unchanged.
