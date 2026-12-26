# Locate runtime condition limits at their source

## Why

A pattern can fail either while visiting candidates or evaluating its
condition. The two paths share a resource limit code. Inferring the source
from that code loses the `where` field on expression limits.

## What Changes

- Mark failures at the operation that produced them. Locate reached
  expression limits at `rules[i].when[j].where` and preserve a more specific
  variable declaration. Keep candidate and binding limits at the pattern.
- Check live, explained, observed and transported errors including the nested
  source of Flow decision failures. Update the documented diagnostic paths.

## Impact

- Affected specs: error
- Affected code: rule matcher, consumer contracts, regression tests and docs
- The source path of direct expression limits changes. Public signatures,
  envelope fields, resource names and execution order stay the same.
