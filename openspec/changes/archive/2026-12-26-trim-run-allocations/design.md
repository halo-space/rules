## Decisions

Keep the evaluator iterative. Try inline space for a shallow expression,
retaining a growable stack and nearest variable attribution for deeper calls.
Borrow immutable binding names from the plan. Test compact single bindings in
hits and scopes, retaining indexed lookup for wider joins. Public results must
own their data. Measure each change before combining it with the next.

For Flow, pass the admitted entry directly to the scheduler. Avoid holding
an extra work item across awaits. Retain the queue for routed messages and
size a lone completion when no other work is outstanding. Keep the same
FIFO order and reservation checks. Do not preallocate from user-controlled limits or clone messages
before fan-out admission.

## Measurement

Save the current release binary and uninstrumented Criterion targets before
edits. Keep identical locked dependencies and inputs across each pair.
Use the host meter to separate input construction, admission, predicate miss,
matched facts, assignment, terminal run and ordered batch. Confirm hot paths
with repeated paired runs of the unmodified host report. Report medians of
like metrics per invocation, distinguishing live allocation peaks and process
RSS. Check normal Criterion workloads without the counting allocator and
record unfavorable results too. No production timers or CI timing gates.
