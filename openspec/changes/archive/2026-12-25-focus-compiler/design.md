## Decision

Keep the frequent Engine::build(input)?.execute(facts)? path. Compiler::new() and Compiler::with_limits(limits) select the compilation environment. Validation and ordinary compilation prepare a plan once. Only compile_cached(input, &cache) borrows a caller-owned cache, so a compiler or a Flow factory never retains it.

Cache owns lookup and publication. Decode and normalize before lookup, include compilation limits in the key, compile outside the lock, and attach execution limits on each returned engine. Validation always checks the definition without cache effects.

## Function isolation

Names and arity cannot identify callbacks. A compiler with any host registration takes its ordinary compilation path even for a built-in-only definition. This keeps cache behavior independent of expression reachability and avoids hidden state, callback identity keys and a new error. Reuse the returned engine for repeated calls.

## Migration

Replace Engine::validate with compiler.validate, build_with with compiler.compile and both cached variants with compiler.compile_cached. Select limits once on the compiler. No configuration builder, aliases or JSON changes.
