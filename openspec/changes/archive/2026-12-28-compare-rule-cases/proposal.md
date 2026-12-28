# Compare rule cases

## Why

A candidate may keep the same decision counts but change the bound facts,
policy winners or the order of effects. Checking expectations or totals alone
can miss those changes.

## What changes

- Extend the standalone case runner with a two-definition comparison mode.
- Share one frozen suite and run each version at most once per case.
- Observe pre-policy and selected bindings through borrowed batch callbacks.
  Keep all comparison, storage, reporting and release decisions in the host.
