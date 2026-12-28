# Check decision-table assignment headers

## Why

A blank action cell emits no action. A target such as `assign:x..bad` can therefore survive import until a later edit fills a cell. Targets belong to the header and have a stable position even when no action is emitted.

## What changes

- Check every assignment header against all declared fact bindings before reading data rows.
- Reuse the compiler's writable path grammar and expression limits through one narrow validation method.
- Locate invalid declarations at the original header column. Keep generated paths for data cell failures.

## Impact

The table importer rejects invalid declarations earlier in both output modes. Rule JSON, evaluation, action counts, policy and ordering stay unchanged.
