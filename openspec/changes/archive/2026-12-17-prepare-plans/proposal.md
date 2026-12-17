# Prepare reusable plans

## Why

Static payloads are parsed repeatedly and recomputed on each execution. Flow scans every outgoing edge at dispatch. Unconnected routes can hide a wiring error.

## What Changes

Implement P2 from docs/issues.md. Compute payloads at compile time, index routes, add opt-in strict validation, share JSON parsing and separate execution responsibilities. Measure costs and check archive isolation. No registry upload or host services.
