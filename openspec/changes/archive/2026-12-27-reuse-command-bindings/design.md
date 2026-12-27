# Design

## Identity

Build the borrowed selection once, charge it before copying, and retain the
owned Matched in the decision. Give action dispatch an explicit borrow of
that record for this hit only. A command borrows the sorted identity during
admission and clones it for its independently owned public record only
after successful charging. Never keep a borrow of fact data across actions
or infer the match from a rule ID. A rule can select several distinct hits.

## Arguments and admission

Reserve command count before preparing arguments. Preview the empty envelope
on a budget copy before evaluating nonempty templates. With no fields to
render, the final charge alone checks the identical empty record. Construct
a fresh scope for each argument evaluation so previous assignments are
visible. Keep the final decision check. Do not cache a byte length or replace
encoder writes with a bulk reservation because first-excess offsets matter.

## Verification

Use the same permuted binding names for an isolated resolution benchmark and
complete engine runs. Record time separately from allocation counts and
peak live bytes. Check empty and single bindings, multiple hits of one rule,
interleaved writes, escaped fields, byte cuts, host calls and observer order
under default and high-precision ordered JSON. Keep measurements outside
the production path.
