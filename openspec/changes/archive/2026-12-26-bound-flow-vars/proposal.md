# Bound Flow variables

## Why

Flow accepts deeply nested JSON variables even when message admission protects
the payload and metadata. Components can receive unchecked values. Dropping
a run or a batch can overflow the process stack without polling any future.

## What Changes

- Bound each variable value to 127 JSON containers at input admission.
- Share structural checks and safe disposal between Message and Vars.
- Preserve message-only preflight, wire formats and message byte accounting.

## Impact

The Flow runtime rejects previously accepted over-depth variables before a
component starts. No new public types, options or error codes are needed.
