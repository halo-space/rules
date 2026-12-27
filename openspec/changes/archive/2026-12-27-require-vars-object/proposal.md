# Require the named Flow variable envelope

## Why

A positional single-element array currently decodes as Vars. Extra members
beside variables are silently discarded, so a misplaced tenant or request
field can disappear before a run.

## What changes

- Require exactly one variables member in a JSON object and an object as its value.
- Preserve arbitrary names and values inside the map and existing duplicate diagnostics.
- Keep transport depth, local admission, per-input byte accounting and disposal unchanged.

## Impact

Hosts sending positional records or extra siblings must use the named variables
object. The Rust API, valid output, messages, completions and runner are unchanged.
