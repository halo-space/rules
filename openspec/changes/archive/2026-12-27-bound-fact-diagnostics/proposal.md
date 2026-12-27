# Bound fact identity text in admission failures

## Why

Shape and duplicate errors precede input byte accounting. Formatting an unchecked ID or type can allocate a large error and then duplicate it in the rule snapshot, the Flow decision wrapper and its nested source.

## What Changes

- Limit the display of each type or ID before building admission messages, leaving ordinary diagnostics unchanged.
- Keep full identities for every semantic check, including duplicate detection, and keep the original error order and paths.
- Compare rejection and snapshot allocation costs with fixed inputs. Verify direct, batched and nested Flow diagnostics.

## Impact

Only the text shown for oversized fields changes. No new public setting, input restriction, error code, envelope field or runtime counter is introduced.
