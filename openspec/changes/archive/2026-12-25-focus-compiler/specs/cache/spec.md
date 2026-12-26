## MODIFIED Requirements

### Requirement: cache ownership is explicit

Only Compiler::compile_cached SHALL consult a caller-provided Cache. No process-global cache is permitted. Compilers with registered host functions SHALL bypass both lookup and publication for all definitions.

#### Scenario: Uncached construction remains independent

- **WHEN** a caller uses Engine::build, Compiler::validate or Compiler::compile
- **THEN** no cache is consulted

#### Scenario: Host registrations cannot leak

- **WHEN** two compilers bind different callbacks with the same name and use the same cache
- **THEN** each engine uses its own callback and the cache contents and recency remain unchanged
