# Charge hit identities before copying them

## Why

A selected hit can bind one large fact under many names. Building the owned
map before checking decision bytes multiplies the ID even on rejected runs.
Commands repeat those bindings and can have less space left than the hit.

## What Changes

- Resolve and order borrowed identities, then admit the selected record
  against the existing compact JSON budget before allocating owned strings.
- Apply the same rule to commands, keeping their count and template checks.
- Compare allocations, error envelopes, hooks and successful decisions with
  the existing runtime. Keep the public model and limits unchanged.

## Impact

- Affected specs: resource-limits, performance
- Affected code: runtime bindings, staged output, action dispatch and host tests
