# Design

- Add Engine::from_value, Compiler::compile_value and Plan::from_value.
  Supply explicit limits through the compiler and matching engine/plan
  constructors. Measure compact JSON for owned values, preserve the raw byte
  checks for text, and normalize object keys before the same typed validation.
  Enforce the parser's container depth bound for structured input. Duplicates
  must be checked before constructing a Value. No second definition language
  or fluent graph builder is needed for the target workflows.
- Runner::batch_with consumes (Context, Message) pairs. The existing message
  form supplies empty contexts to the same stream. Keep options shared,
  concurrency across items, serial per-item branches, lazy pulling and FIFO.
- Register decision::Factory::new(compiler) with an optional with_observer
  constructor receiving the invocation context. Compile once per node without
  using the shared plan cache. Construct a fresh observer for each invocation.
  Preserve the underlying rule cause, node and execution step.
- Split registration, configuration/build and execution by responsibility.
  The output enum accepts decision (default) and facts. Select the route from
  the full decision before projecting the payload. Facts mode intentionally
  drops intermediate events, updates and commands. Enforce all rule limits
  before projection and all flow limits on the emitted message.
- Give the local candidate packages distinct 0.4 and 0.2 lines. The rule
  limits gained fields and the flow factory now takes configuration. The
  new flow source needs the structured rule compiler and cannot resolve to
  the released 0.3 rule library. Keep registry examples pinned to releases
  until a separate publish operation.
