# Preserve literal JSON keys

## Why

With arbitrary precision enabled, the ordinary JSON object
`{"$serde_json::private::Number":"21"}` can turn into a number. Re-reading
an already parsed business value as a generic Value can repeat the conversion
inside a rule or a Flow factory. This can change both a decision and its cache key.

## What Changes

- Preserve literal object keys and distinguish real numbers during decoding.
- Preserve arbitrary JSON values through rule compilation, configuration and embedded rules.
- Cover decoded duplicates, key order, number precision, byte limits and cache isolation.

## Impact

Keep the existing JSON entry point, error types and dependencies. Hosts must
supply original text or intact structured values. A value converted by another
decoder before this boundary cannot be reconstructed.
