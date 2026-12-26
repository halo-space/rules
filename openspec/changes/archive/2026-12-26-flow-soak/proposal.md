# Exercise Flow lifetimes across repeated runs

## Why

A single execution cannot reveal state or references retained across many
cancellations and plan replacements. The host needs reproducible evidence
that it can reuse a runner and retire older versions.

## What Changes

Add an offline integration test target using only public consumer APIs.
Run bounded sequences in the normal test suite and allow longer local runs.
Cover joins, cancellation, abandoned streams, cache changes and in-flight
work spanning a version switch. Document the exact lifetime checks.

## Impact

Tests and documentation only. No production probes, persisted state, new
dependencies, timing thresholds or changes to the resource report format.
