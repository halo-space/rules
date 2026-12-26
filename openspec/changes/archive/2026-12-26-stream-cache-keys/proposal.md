# Stream plan cache keys

## Why

Cached rule compilation encodes a definition for admission and then stores
another complete compact string temporarily to construct its key. Hot hits
still pay for this string and its growth.

## What Changes

- Measure hot lookups from owned values and borrowed text in the host harness.
- Share compact byte accounting with canonical key generation when the input
  is already in key order. Bound temporary encoding space for all definitions.
- Keep raw text, parsing, depth, compact size and normalization in their
  existing order of precedence. Preserve cache identity, weight and isolation.

## Impact

- Affected specs: cache
- Affected code: internal JSON admission, rule compiler, plan cache and tests
- No public API, cache policy, dependency or Flow behavior change.
