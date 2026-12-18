# Adopt concise public names

## Why

The agreed P5.4 review identified redundant type prefixes and two names for
the same command collection and selection count. Clients need a consistent
API across rules, observation and Flow decisions.

## What Changes

- **BREAKING** Expose error codes under each crate's error module and the
  fact conversion trait under rules::fact. Use Update and Command for records.
- **BREAKING** Use commands for the decision array and selected for the
  post-policy count in Rust and JSON. Apply the same contract to full Flow outputs.
- Update clients, documentation, boundary tests and examples together, without
  aliases or input schema changes.
