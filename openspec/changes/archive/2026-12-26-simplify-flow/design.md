## Registration

Registry holds factories and validates unique kinds. bind adapts a shared async handler with borrowed node context. register accepts a Factory, including functions and capturing closures that validate one configuration and return a concrete Component. Keep boxed sendable futures for borrowed callbacks. Only constructed components need shared ownership.

## Construction

Runner::build and build_with delegate to graph compilation. Plan is immutable internal storage. Runner::id exposes graph identity. Cloning a runner shares components without consulting the registry or rerunning factories. No registry-owned limits, plan cache or mutable global state.

## Execution

run::Input groups Vars and Message with conversions from Message and (Vars, Message). Vars never enter Options or the wire message. run uses defaults, run_with accepts Options. explain and batch take the same input shape and explicit controls. check remains a borrowed message check. check_batch accepts the same item forms as batch. Validate width before converting the iterator, convert items on demand, preserve ordered buffered execution and distinct item variables. Empty iterators may require explicit item types.

## Release boundary

Keep the published version's quick start separate from the new source client. Retire the public Plan, Runner::new, run_with_options and batch_with. Migrate run_with(vars, message) to run((vars, message)).
