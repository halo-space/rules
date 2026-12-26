# Separate Rust version comparison from minimum-version runs

## Why

The external report always emits a passing `minimum_rust` check with zero
tests, including on a newer stable compiler. The numeric lower bound alone
cannot establish which consumer suite ran on the declared minimum.

## What Changes

- Compare the consumer compiler selected by Cargo with the highest declared minimum.
- Report version comparison and the result of the minimum consumer run separately.
- Require an exact release in the dedicated minimum job. Keep the workspace
  test step independent of the external consumer report.

## Impact

Version the report as `halo-space.contract.v2`. Only real test areas carry
counts. Keep both library APIs, package versions and compiler requirements.
