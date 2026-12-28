## Responsibility

The standalone case tool owns output buffering. The engine, Flow runtime, CSV importer and coverage aggregator keep their current contracts. Match snapshots keep their separate per-batch entry limit. The new bound covers retained report bytes across inputs. It does not limit the input suite, active decisions, paths currently being compared, allocator overhead or process RSS.

## Encoding and storage

Serialize each assertion row and each comparison detail once. Borrow identifiers and paths while writing comparison details. Use serde_json for values, including variable-length keys, and preserve field order. Keep the existing per-case first assertion mismatch, 32 details per comparison channel, truncation flag and 160-byte previews.

Keep at most 1 MiB of serialized row data before switching to an anonymous temporary file, with a small fixed I/O buffer. The OS closes and removes temporary storage on handle release. Hosts must choose a suitable temporary directory for potentially sensitive reports. Avoid storing a second copy of the full report. Publish only after collection succeeds.

## Overflow

Count the compact UTF-8 JSON `cases` array exactly, including brackets, commas, escapes, summaries, names, diagnostics, rule IDs, paths and previews. The fixed outer keys, counts and newline are outside this allowance. Equality with 32 MiB is valid. A larger array records the first crossing case, stops retaining bytes and counts the remaining encoded output. A difference is established by comparison independently of retention. Continue grading and report the final number of failed or changed cases and the total. Exit 2 without a partial report, even for all-equal cases or an expected rule error. Split the suite to get details. Never classify buffer I/O failure as a successful assertion, a rule difference or an ordinary size overrun.

## Checks

Test exact fit, one byte over, multiple cases, late differences, long identifiers and field paths, escaping, errors on both sides, detail truncation and temporary storage failure. Compare in-budget stdout and exit codes to the previous implementation, and measure peak resident memory in isolated release processes.
