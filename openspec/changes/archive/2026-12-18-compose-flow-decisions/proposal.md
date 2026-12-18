# Compose decisions in host applications

## Why

A host needs independent tenant contexts in ordered batches, a way to chain
rule steps, and control over the functions and limits a step can use.
Applications often already have JSON values for their rules and graphs.

## What Changes

Cover P2.1 through P2.4 in docs/issues.md. Accept structured definitions,
allow contextual batches, select final facts explicitly as decision output,
and bind a compiler and optional observer factory during registration.
Keep business services, persistence and delivery in the host.
