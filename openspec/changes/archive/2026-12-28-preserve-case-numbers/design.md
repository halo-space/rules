## Boundary

Use serde_json's `arbitrary_precision` in the independent `halo-cases` manifest, matching `halo-table`. Feature unification within this binary covers both the compiler and fixture decoder. Preserve the existing rule compiler, `rules::json::decode`, typed outcomes and bounded previews. Keep the standalone tool out of the library workspace. Do not add a second numeric parser, CLI switch or engine setting.

## Semantics

Compare typed output records using their existing JSON representation. An exact integer must not pass as its rounded neighbor. Distinct decimal representations preserved by serde_json can produce an output difference. Expressions continue to apply the engine's integer and floating-point contracts. Quoted IDs, null, absent keys and objects containing literal serde marker keys stay distinct. The host still needs equivalent decoding when consuming the same artifacts.

## Verification

Use original JSON text or integer-safe fixtures so a test cannot round its own oracle. Verify explicit mismatches and unchanged controls, replay of assigned facts and action output, and the executed rule on either side of a stub threshold. Check a real CSV import with a large numeric payload. Retain ordinary examples and exit codes. Recheck the library dependency graphs independently.
