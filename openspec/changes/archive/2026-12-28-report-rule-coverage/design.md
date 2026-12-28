# Rule coverage boundary

## Evidence

Compile once with the same frozen stubs as replay. Accept validated cases with
or without assertions. Do not grade expectations, compare versions, send output,
store inputs, infer unreachable business paths or choose rollout thresholds.
Use the public inspection and explanation APIs. Do not change execution,
observers, limits, decision JSON or either library's public interface.

## Units

Keep source indexes. Each enabled rule contributes once to its strongest
observed state over successful decisions. An input tests a rule if the first
pattern has candidates or is negative. A missing positive or existential input
does not test a condition. Absence can satisfy a negative pattern. Successful
selections count as executions even with no actions. Count tested, matched and
executed cases once per rule per input, and count all hits and selections
separately by binding. Never count disabled declarations as gaps.

For each enabled pattern count actual reaches, zero-candidate reaches and
passing stages in successful cases, including stages skipped by earlier
failures as zero visits. Record failed-case visits and interruptions separately.
A visit with zero candidates is different from a skipped stage.

## Failures and limits

An input, match, policy, action or output error yields no decision. Count the
failed case once, aggregate only its reached steps as failure evidence and
continue. Retain at most 32 named error summaries in input order. Report the
number omitted. Keep counters and one current explanation, never the matrix
of cases by rules or any decision payload in the report. The host still owns
sample selection, data handling and process limits.

Exit 0 for complete runs even with coverage gaps, 1 for a report containing
failed executions, and 2 for invalid setup or a definition that cannot compile.
An empty or fully disabled plan has zero enabled rules and no percentage.
