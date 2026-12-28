# performance Specification

## Purpose

Define reproducible matcher performance baselines and the benchmark timing and
fixture boundaries used to compare optimizations.
## Requirements
### Requirement: benchmarks measure reusable Engine execution

Matcher benchmarks SHALL measure `Engine::execute` with a precompiled Engine and
SHALL exclude rule compilation and fact fixture cloning from timed iterations.

#### Scenario: one benchmark iteration

- GIVEN a precompiled Engine and prebuilt facts
- WHEN Criterion prepares and times one iteration
- THEN fact cloning occurs in batch setup
- AND the timed routine executes the Engine and consumes its Decision

### Requirement: benchmarks cover stable candidate scales

Matcher benchmark groups SHALL cover 100, 1,000, and 10,000 candidate facts and
SHALL report candidate throughput.

#### Scenario: benchmark parameterization

- GIVEN one matcher scenario
- WHEN its Criterion group is registered
- THEN it contains benchmark IDs for 100, 1,000, and 10,000 candidates

### Requirement: benchmarks cover Alpha filtering

The benchmark suite SHALL include a current-binding-only Alpha condition with a
deterministic mix of matching and non-matching facts.

#### Scenario: half of candidates match

- GIVEN alternating active and inactive order facts
- WHEN the Alpha benchmark executes
- THEN each scale exercises a linear candidate filter

### Requirement: benchmarks compare indexed and fallback Joins

The benchmark suite SHALL include supported string lookup, supported numeric
lookup, deliberately ineligible numeric fallback, and comparable composite
versus single-component equality lookup scenarios.

#### Scenario: supported string keys

- GIVEN string user and order identifiers
- WHEN the indexed-string Join benchmark executes
- THEN the M9.3 Beta lookup path is eligible

#### Scenario: supported numeric keys

- GIVEN numeric user and order business keys
- AND the direct-path equality is the first ordered predicate
- WHEN the indexed-number Join benchmark executes
- THEN the M9.3.3 numeric lookup path is eligible

#### Scenario: deliberately ineligible numeric lookup

- GIVEN the same numeric fixtures and residual condition as indexed-number
- AND a harmless Alpha predicate appears before the equality Join
- WHEN the fallback-number benchmark executes
- THEN current lookup extraction is ineligible
- AND matcher uses ordered candidate scanning with the same business Hits

#### Scenario: composite versus single-component lookup

- GIVEN identical multi-tenant facts and expected Hits
- WHEN indexed-composite and indexed-single-component benchmarks execute
- THEN the composite case indexes both tenant and user key
- AND the single-component case indexes tenant only before evaluating residual
  predicates

### Requirement: benchmarks cover quantified full scans

The benchmark suite SHALL include `exists` and `not` conditions whose fixture
ordering forces all candidates to be inspected.

#### Scenario: exists match is last

- GIVEN only the final signal satisfies the Alpha condition
- WHEN `exists` executes
- THEN it scans through the full candidate sequence before matching

#### Scenario: not has no match

- GIVEN no signal satisfies the Alpha condition
- WHEN `not` executes
- THEN it scans the full candidate sequence before preserving the binding

### Requirement: performance instrumentation does not change runtime contracts

Benchmark support SHALL NOT add performance counters to Decision, Fact, Engine,
Memory, or the public API.

#### Scenario: normal library consumer

- GIVEN the benchmark feature is not being run
- WHEN a consumer builds and executes rules
- THEN production behavior and dependencies remain unchanged

### Requirement: plan cost measurement

Benchmarks SHALL cover construction, one execution of a prepared plan and repeated execution for rules with dependent payloads and a flow with multiple routes.

#### Scenario: compare the same workloads

- **WHEN** the benchmarks run before and after preparation changes
- **THEN** results record the workload and timing boundaries separately

### Requirement: Comparable runtime cost measurements

The project SHALL record reproducible compilation times with unused declarations, fact slot storage, cache latency and lock waits at varying hit rates and concurrency, and a mixed-duration branch comparison with peak pending output.

#### Scenario: Early admission can expose side effects

- **WHEN** a sliding window can start more work before an earlier failure is known
- **THEN** the runner retains the group admission contract and the comparison documents the difference

### Requirement: Resource measurements stay at the host boundary

The repository SHALL provide a reproducible host-side measurement command that
reports rule and Flow allocation deltas, allocator peak bytes, Flow latency
percentiles and child-process peak RSS. The measurement code SHALL live under
`ci/` and SHALL not add monitoring state to the rules or Flow runtime.

#### Scenario: A host runs the resource report

- **WHEN** the host runs the documented measurement command with the declared
  stable toolchain and release profile
- **THEN** it receives one machine-readable report containing allocation,
  memory and latency fields for the fixed datasets

#### Scenario: Runtime behavior is unchanged

- **WHEN** normal library tests and examples run without the measurement crate
- **THEN** no monitoring counters, observers or sampling hooks are required in
  production APIs

### Requirement: Measurements are bounded and reproducible

The resource benchmark SHALL warm up before measuring, use deterministic input
sizes and cooperative Flow work, state its measured regions and avoid absolute
performance assertions. Percentiles SHALL be calculated from recorded batch
samples, and host RSS SHALL be identified as machine-dependent.

#### Scenario: A consumer compares two runs

- **WHEN** the same toolchain, profile, dataset and host measurement command
  are used twice
- **THEN** the output fields and measurement boundaries are comparable without
  treating small wall-clock differences as failures

### Requirement: Host observations use one versioned envelope

The resource measurement tool SHALL emit one versioned JSON envelope with
producer metadata, measurement configuration, normalized workload runs and
host process measurements. Rule and Flow runs SHALL use the same metric shape.

#### Scenario: A host stores observations from both runtimes

- **WHEN** the host runs the resource measurement command
- **THEN** the report contains `schema`, `tool`, `measure`, `runs` and `host`
- **AND** each run contains latency percentiles, allocation counts and peak
  allocation bytes under the same field groups

### Requirement: Invalid observations fail at the host boundary

The host wrapper SHALL validate required fields, types, non-negative values and
the declared sample count before adding RSS or printing a report. It SHALL
return a non-zero status for an invalid benchmark payload.

#### Scenario: A benchmark emits a partial payload

- **WHEN** a required run or metric is missing
- **THEN** the host wrapper rejects the payload without emitting a resource
  observation

### Requirement: Runtime monitoring remains external

The observation envelope and validation SHALL live under `ci/` and SHALL not
add counters, RSS sampling, exporters or observation state to the rules or Flow
runtime APIs.

#### Scenario: A normal consumer builds the libraries

- **WHEN** a consumer uses the published crates without the measurement tool
- **THEN** no resource observation type or monitoring dependency is required

### Requirement: Preserve matcher history

The project SHALL keep historical comparison datasets, boundaries and measurements with a reference to the old source revision. Active benchmark targets SHALL use the supported execution path.

#### Scenario: Revisit the experiment

- **WHEN** a reader checks cold and warm measurements
- **THEN** the documentation distinguishes historical commands from runnable scan benchmarks

### Requirement: Repeated Flow runs have a host-side regression suite

The repository SHALL exercise repeatable sequences through the public Flow
API in the normal test suite and support an extended offline run. Checks
SHALL use deterministic state and lifetime assertions, without production
instrumentation or timing thresholds.

#### Scenario: A runner is reused after failure or cancellation

- **WHEN** the host alternates success, partial failure and cancellation across repeated runs
- **THEN** subsequent work with fresh controls observes only its own input, metadata, variables, counters and pending work
- **AND** dropping a waiting batch releases its in-flight tasks and cancellation listeners

#### Scenario: A batch spans an active version change

- **WHEN** a host replaces its runner after a batch has started
- **THEN** the admitted batch uses the previous version and new requests use the replacement
- **AND** clearing the rule cache does not invalidate either handle
- **AND** the host verifies the old component releases its bound engine after drain and the last old handle is dropped

### Requirement: Small execution paths avoid redundant temporary allocations

The runtime SHALL evaluate simple scalar comparisons without allocating a
stack per candidate. Internal hits SHALL borrow plan-owned binding names.
Admitting the entry message of a Flow SHALL not require allocating a separate
backlog. Optimizations SHALL preserve public results, limit accounting and
diagnostics.

#### Scenario: An expression becomes more complex

- **WHEN** nested expressions or multiple fact bindings exceed inline storage
- **THEN** evaluation preserves lazy variables, short-circuit order, the first error path and all binding identities

#### Scenario: A linear flow branches

- **WHEN** the entry message expands to several ready items
- **THEN** the same FIFO order, per-message and aggregate reservations, completion order and cancellation checks apply

### Requirement: Performance comparisons keep the workload fixed

Changes targeting measured execution costs SHALL compare the same workloads
and build profiles, report allocation and latency changes separately and
distinguish peak live allocation bytes from process peak RSS.

#### Scenario: A measured improvement is recorded

- **WHEN** a maintainer documents a before and after resource comparison
- **THEN** the host, sample boundaries, command, aggregation and limitations are stated
- **AND** the measurement does not add runtime observability fields or a machine-specific performance gate

### Requirement: Equality storage follows nesting depth

Successful scalar equality SHALL avoid allocating a traversal stack. A single
`in`, `not in` or `list.contains` search SHALL share traversal storage across
visited values and release it when the search ends. Only the maximum active
nesting depth SHALL determine the needed traversal capacity.

#### Scenario: A long scalar search misses

- **WHEN** all array elements are scalars comparable with the needle and none matches
- **THEN** extending the search SHALL NOT create an allocation per comparison

#### Scenario: A nested search continues after a mismatch

- **WHEN** a nested comparison short-circuits with unfinished siblings
- **THEN** the next candidate SHALL start with no pending comparisons
- **AND** the first match or first reached type error SHALL stop the search

#### Scenario: A maintainer compares membership costs

- **WHEN** the comparison workload runs before and after a change
- **THEN** it SHALL measure allocation calls and uninstrumented latency separately for fixed input sizes and match positions
- **AND** the measurement SHALL stay outside production packages

### Requirement: Cache contention measurements identify concurrent work

A host benchmark SHALL measure public cache reads and small compiler requests
during final plan release for clear, capacity eviction and weighted eviction.
It SHALL distinguish reader latency from writer duration and verify overlap
without introducing sleeps in destruction or production instrumentation.

#### Scenario: A contention comparison is reported

- **WHEN** the same release workload is measured before and after a cache change
- **THEN** report the input size, sample selection, reader operation, writer operation and timing limitations
- **AND** no machine-specific latency threshold is required for correctness

### Requirement: Repeated membership reads use bounded storage

A read-only `in` or `not in` comparison SHALL borrow path-backed JSON lists
without copying their contents. A repeated read of the same immutable payload
array within one scope SHALL avoid full revalidation while its successful
check is retained. Reuse SHALL take constant space per scope with no shared
plan mutation.

#### Scenario: A long prepared list matches at its first element

- **WHEN** multiple candidates search the same prepared list in a scope
- **THEN** the first read checks the complete list and subsequent first hits can use the checked reference
- **AND** a reproducible host workload reports timing and allocation counts for first, last and missing keys

### Requirement: Forwarded messages avoid repeated traversal

Flow SHALL skip repeated depth walks and compact encodings when forwarding
an unchanged, successfully measured message or its clones within the
current size limit. Ordinary disposal of a measured message SHALL not
repeat the depth check. Storage SHALL remain bounded per message.

#### Scenario: Forwarding through a parallel group

- **WHEN** an admitted message is fanned out, staged and forwarded unchanged to completion
- **THEN** all branches can use the original measurement while preserving their separate charges
- **AND** a host workload compares different message sizes, fan-out counts, concurrency widths and newly rebuilt outputs

### Requirement: Join memory measurements use fixed visits
The host benchmark SHALL measure mixed joins with fixed candidate counts and
vary prefix and predicate counts. It SHALL check visits and hits, exclude input
preparation and compilation, and separate peak allocation from latency.

#### Scenario: Predicate count changes
- GIVEN identical candidates and a fixed number of prefixes with no final matches
- WHEN the host varies the number of passing Alpha predicates before a false Join
- THEN visits and hits stay fixed for that prefix count and the report identifies the workload

### Requirement: Measure selection separately from execution

Policy comparisons SHALL distinguish selection time on complete hit vectors
from execution time and peak allocation. They SHALL cover mixed ranks, partial
ties and equal ranks, and verify selected results or the exact unique conflict.

#### Scenario: A large tied set

- **WHEN** all four policies are measured on the same hit count
- **THEN** the result identifies the rank distribution and the measured window
- **AND** the selection window excludes matching, output construction and test validation

### Requirement: Measure work after parallel staging overflow

Staging measurements SHALL isolate prebuilt component replies from the cost
of constructing their values and distinguish a single large emission from
multiple returning peers. They SHALL verify exact diagnostics and settlement.

#### Scenario: Mixed overflow samples

- **WHEN** a staging optimization is measured
- **THEN** the report includes early overflow, an exact fit, cached and fresh data and a late rejection
- **AND** it distinguishes necessary diagnostic work from avoidable work

### Requirement: Variable alias storage is independent of chain length

A direct alias chain SHALL NOT clone JSON, allocate an evaluation frame or
reserve another value cell per alias at execution time. Host measurements
SHALL separate allocator instrumentation from latency samples.

#### Scenario: Many names reference one large value

- **WHEN** one source and a chain of direct names expose the same large string or array
- **THEN** the number of runtime result cells and copies for that source stays constant
- **AND** the engine preserves independent costs for arguments, constructed results and outputs

### Requirement: Rejected hit memory follows binding count rather than repeated ID size

Host measurements SHALL isolate the execution of a compiled rule binding
one prebuilt fact repeatedly. They SHALL distinguish extra live allocation
peak from process memory and measure latency separately.

#### Scenario: Reject an oversized selected record

- **WHEN** a large ID is bound once and under many distinct names at a fixed small decision budget
- **THEN** rejected output retains only binding metadata and diagnostics, without an owned copy of the ID per binding
- **AND** a successful control still returns all ordered bindings

### Requirement: Variable reset work follows initialized sources

Candidate changes SHALL reset only initialized source slots. Reset work SHALL
be independent of unused declarations, without an additional heap allocation
per switch. Measurements SHALL separate reset timing from full join timing
and allocator instrumentation.

#### Scenario: Many declared sources and a sparse read set

- **WHEN** a condition reads one variable out of many and then changes candidate
- **THEN** only that initialized result requires removal
- **AND** a fully skipped condition leaves no results to clear

### Requirement: Field storage does not multiply input data

Storing independent reads of the same immutable JSON field SHALL NOT copy
the field payload per variable. Slot bookkeeping MAY grow with the number of
distinct declarations. Measurements SHALL separate input construction and
compilation from execution and compare allocation peaks with an alias control.

#### Scenario: Many declarations read a large string

- **WHEN** a predicate requests 48 distinct variable paths to the same 64 KiB input string
- **THEN** the evaluator stores the input by reference without retaining 48 copies of its bytes
- **AND** original expression inspection and all observable outcomes are preserved

### Requirement: Bounded storage for sibling bindings

A group of sibling matches SHALL share the existing prefix without copying
its full set of names and handles per child. Releasing a long prefix SHALL
use bounded call stack space including on failure.

#### Scenario: A wide prefix followed by a large fan-out

- **WHEN** 64 names precede a stage matching 1,024 candidates under first policy
- **THEN** the matcher keeps the prefix once and a constant amount of row storage per sibling
- **AND** a host benchmark compares execution allocations and latency with narrow and all-policy controls

### Requirement: List argument measurement

A host-side benchmark SHALL measure complete list calls with input creation
outside the measurement and separate timing and allocation runs.

#### Scenario: Compare builtin costs

- **WHEN** measuring list.length and list.contains on matching inputs before and after an optimization
- **THEN** include first hits, last hits, misses and a membership operator control
- **AND** report allocation calls, peak live byte increases and latency under default and high-precision ordered JSON

### Requirement: Join miss measurement

Host measurements SHALL isolate allocations, peak live heap growth and
elapsed time of joins with missed index buckets and unused variables.

#### Scenario: Repeated empty buckets

- **WHEN** 1,024 prefixes probe one candidate with no matching keys
- **THEN** increasing unused variable declarations from zero to 128 adds no per-prefix slot allocations
- **AND** the matcher records exactly 1,025 candidate visits
- **AND** the comparison includes successful lookups, wide prefixes and ordered scan controls

### Requirement: Reproducible join key measurements

The host benchmark SHALL report relative live allocation peaks, allocation
counts, visits and hits for repeated and distinct wide numeric join keys.

#### Scenario: Width changes

- **WHEN** a host compares an equality to a wider set of duplicate or independent components
- **THEN** it measures execution after preparing the input and engine and checks visits and matches

### Requirement: Variable storage follows actual use

A scope SHALL allocate no heap storage for variable slots before a successful
write and SHALL store a single source result without a heap table regardless
of declaration count or source index. Additional storage SHALL preserve
published references, lazy evaluation order, alias identity, host calls,
failure paths and variable budgets. Candidate changes SHALL release only
initialized results and reset their byte charge. Prefixes and actions SHALL
start with independent results.

#### Scenario: A skipped or unused variable set

- **WHEN** a prefix or action uses only ordinary fields or skips all variables
- **THEN** no per-scope variable table is allocated and no variable is evaluated

#### Scenario: A source and its aliases

- **WHEN** one high-index source is read through several names
- **THEN** the source runs once per candidate or action and uses no heap table
- **AND** a later failed store leaves previous results and charges unchanged

#### Scenario: A larger read set

- **WHEN** evaluation writes additional independent sources while earlier values are borrowed
- **THEN** the earlier references remain valid and each distinct call occurs in the original order
- **AND** the next candidate cannot observe any previous value

#### Scenario: Reproducible measurements

- **WHEN** measuring variable initialization costs
- **THEN** the host records allocation calls, peak live byte growth and separate elapsed times for nonempty joins and actions with zero, sparse and dense reads

### Requirement: Reuse selected identities within a hit

Command construction SHALL resolve and order output binding identities
only once per selected hit, including when many commands are emitted.
A hit without commands SHALL NOT require an extra command identity cache.
Each command SHALL retain independent owned output and the same compact
JSON field and binding order after admission.

#### Scenario: Multiple commands around an assignment

- **WHEN** two commands of one hit read the same field before and after assignment
- **THEN** their identities match the admitted hit and their arguments reflect each action's current data
- **AND** another hit of the same rule uses its own admitted identities

#### Scenario: Resource limits

- **WHEN** a subsequent command is rejected by a count or byte limit
- **THEN** count admission still precedes the envelope check and an oversized envelope skips all argument calls
- **AND** charging preserves the first excessive JSON write, rule and action path without cloning rejected bindings

#### Scenario: Measurement controls

- **WHEN** evaluating this optimization
- **THEN** measurements separate identity preparation from complete execution across binding widths and zero, one and multiple commands
- **AND** complete execution includes allocation and latency controls with and without argument reads

### Requirement: Membership borrows constructed lists

A membership search over an evaluated array literal SHALL reuse the evaluated operands without copying referenced fields into a second JSON array. The three search forms SHALL share strict ordered equality, preserving their own expression evaluation order and limits. No element comparison SHALL start before construction and its checks succeed.

#### Scenario: A borrowed first member matches

- **WHEN** a list literal contains repeated large input fields after a matching first item
- **THEN** each reached element still contributes to the logical array budget
- **AND** comparing the list does not allocate copies of those fields

#### Scenario: A later evaluation fails

- **WHEN** a reached member matches or has an incompatible type but a later element fails evaluation or a budget check
- **THEN** the original evaluation failure and source take precedence over comparison

#### Scenario: Comparison stops in order

- **WHEN** a fully constructed list is searched
- **THEN** the first match skips subsequent comparisons and an earlier type error is preserved
- **AND** not in negates only the successful search result before checking the final boolean budget

#### Scenario: A maintainer compares costs

- **WHEN** the literal membership workload is run
- **THEN** allocation counts, peak extra live bytes and separate latency samples cover first hits, last hits and misses with list.contains as a control

### Requirement: Empty event construction uses a single staged charge

An event with omitted payload or an empty payload object SHALL use the same empty object output. After checking the event quota it SHALL commit without building an action scope or previewing a second copy of the record. Every event SHALL borrow its rule ID and name until the complete record passes the staged byte check. These changes SHALL preserve the independent final decision check and original error paths, observer callbacks and event order.

#### Scenario: A selected rule emits consecutive empty events

- **WHEN** a rule interleaves omitted payloads, empty objects and rendered actions
- **THEN** each event keeps its own ordered output and successful action notification
- **AND** populated templates still read current facts and preview their envelope before field evaluation

#### Scenario: Count and byte limits compete

- **WHEN** a full event quota and insufficient bytes would both reject the next event
- **THEN** the quota error wins and no action notification is emitted for that event
- **AND** with quota available the first excessive compact write reports the original byte error and action index

#### Scenario: Final framing exceeds the decision budget

- **WHEN** every action fits but the final decision exceeds the byte limit
- **THEN** all successful action notifications precede one terminal error and no partial decision is returned

#### Scenario: A maintainer compares empty event costs

- **WHEN** measuring complete executions with varied binding widths, event counts and name lengths
- **THEN** the host SHALL measure allocations and peak extra live bytes separately from latency and include count rejection, byte rejection and populated controls

### Requirement: Object key ordering borrows input names

The evaluator SHALL keep traversal frames bounded by active nesting depth. It SHALL consume an already sorted key order from either side directly. When neither object supplies that order, it MAY use separate scratch space proportional to the keys of active unordered objects. Ordering SHALL NOT clone names or JSON values or mutate inputs.

#### Scenario: A search compares many unordered objects

- **WHEN** a candidate differs with some field names still pending
- **THEN** the next candidate starts with no pending fields from the previous comparison
- **AND** the same key storage capacity is reusable until the search ends

#### Scenario: Inputs are already ordered

- **WHEN** either object presents its keys in ascending string order or the key sets differ
- **THEN** no key sorting buffer is required

### Requirement: Equality borrows completed literal arrays

Equality and inequality SHALL compare fully evaluated array operands without cloning borrowed elements into temporary JSON arrays. They SHALL preserve expression evaluation order, logical budgets, strict type errors and ordered comparison. Existing JSON pairs SHALL retain their direct iterative comparison.

#### Scenario: Large borrowed elements appear repeatedly

- **WHEN** a literal array references a large field multiple times and is compared with another literal or a JSON array
- **THEN** each occurrence still consumes its logical value budget
- **AND** comparison uses borrowed elements with traversal storage determined by nesting rather than field size

#### Scenario: Evaluation precedes comparison

- **WHEN** operands differ at the first element or in length and a later reached expression fails evaluation or a limit
- **THEN** the evaluation failure retains its original priority, location and callback order
- **AND** an outer boolean short-circuit still skips an unreachable comparison

#### Scenario: A type mismatch is conditional

- **WHEN** both operands have been evaluated
- **THEN** unequal lengths or an earlier unequal element skip later type mismatches
- **AND** a reached mismatch retains its original left and right types for both operators

#### Scenario: A maintainer measures the change

- **WHEN** comparing implementations on the same complete execution workloads
- **THEN** allocation calls and peak additional bytes are measured separately from latency, with existing JSON arrays and scalar controls

### Requirement: Actions borrow evaluated values through staged checks

Assignments and expression fields in event and command templates SHALL avoid copying borrowed value data for the destination until the corresponding staged charge succeeds. They SHALL preserve quotas, target and depth validation, original compact write order, error locations, update visibility and callback order.

#### Scenario: Assignment errors compete

- **WHEN** an assignment would exceed the staged decision budget
- **THEN** quota, expression, target and composed depth errors retain priority in that order
- **AND** a rejected update does not write the fact, emit a successful action callback or rerun the expression

#### Scenario: A template field would not fit

- **WHEN** a borrowed value or completed array exceeds the remaining field budget
- **THEN** the first excessive write and nested path are preserved without materializing that field
- **AND** later expressions are skipped and previously completed action callbacks are preserved

#### Scenario: Successful assignments feed later actions

- **WHEN** a staged update fits
- **THEN** later actions see the updated fact, earlier records retain their independent values and each committed action is observed exactly once
- **AND** complete decision admission still occurs after the final action and may fail separately

#### Scenario: A maintainer compares copy costs

- **WHEN** a host measures assignments and templates
- **THEN** separate allocation and latency runs include success, staged rejection and final decision rejection controls

### Requirement: Pending budget measurements cover both phases

The repository SHALL provide a reproducible host benchmark for compact owned
values waiting in static payloads and runtime variables.

#### Scenario: Compare candidate defaults

- **WHEN** evaluating a default change
- **THEN** measure both admitted and rejected chains, include explicit finite and disabled controls, and record allocation peaks separately from latency
- **AND** distinguish logical pending bytes from process memory

### Requirement: Host load and fault exercises

The host SHALL provide bounded, locally replayable workloads for Rules and Flow
with explicit sample provenance. It SHALL NOT add admission queues, retries,
write deduplication, rollout controls or measurement dependencies to the runtime.

#### Scenario: Capacity and cold start

- **WHEN** the host supplies a width and expansion distribution
- **THEN** the exercise verifies wide binding results and precise budget rejections
- **AND** measures empty-cache compilation plus execution separately from warm reuse

#### Scenario: Bursts and slow dependencies

- **WHEN** the host injects simultaneous arrivals, suspended work and transient errors
- **THEN** the exercise verifies bounded concurrency, ordered drain, rejection accounting, timeout, cancellation and recovery without duplicate commits

#### Scenario: Roll back a failed candidate

- **WHEN** a new version fails after admission
- **THEN** new requests resume on the prior version, in-flight work retains its admitted version and retired handles are released after drain
- **AND** the host verifies replay suppression and reports recovery latency

#### Scenario: Review results

- **WHEN** all exercises complete
- **THEN** a versioned host report distinguishes synthetic and host-supplied distributions, successful latency percentiles, per-process peak RSS, backlog, rejection and write integrity
- **AND** optional host limits may flag measured failures without imposing universal machine performance thresholds
- **AND** invalid configurations, timed-out workers or incomplete evidence cannot yield a passing report

### Requirement: Fixed route memory comparison

Host benchmarks SHALL measure Flow construction and registered preview using a repeatable graph with many nodes, a shared handler and individually wired edges.

#### Scenario: Increasing declaration width

- **WHEN** comparing narrow and wide handlers on the same graph
- **THEN** measurements distinguish retained heap bytes, peak heap bytes and allocation calls for plan and preview
- **AND** reports disclose preparation, result lifetime and the cost of any shared lookup, with no absolute CI performance threshold

### Requirement: Wide replay measurement

Host measurements SHALL compare narrow and wide binding replays using identical inputs, policy and hit counts across runner versions.

#### Scenario: Many matches share a prefix

- **WHEN** the host compares the same versions under first with many raw hits and one selection
- **THEN** the benchmark records per-process peak RSS and elapsed time, checks output and exit status and includes the logical binding limit
- **AND** it identifies measurement scope without imposing a machine-specific speed or memory threshold

### Requirement: Release performance controls

The project SHALL retain reproducible full-hit joins, dense variable reads and equal-rank policy comparisons against fixed inputs, preserving policy order, resource accounting, host callback order and result identity.

#### Scenario: Retesting small historical regressions

- **WHEN** a maintainer compares historical and current execution
- **THEN** the report distinguishes release references from a paired working-tree control and describes latency, allocation and counter checks
- **AND** a change in raw timing alone does not relax any semantic or resource boundary
