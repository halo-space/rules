# Binding admission

## Accounting

Count the same logical rows as `Stats.bindings`. One execution shares a counter across enabled rules. A retained prefix costs one row even when its storage is shared. Seeds, rejected candidates, empty outputs, lookup construction and temporary candidate handles cost zero rows. The default permits ten full default-width stages. Hosts can lower it or opt into more work. A row limit bounds logical expansion, not process memory.

## Ownership and precedence

The matcher budget owns both limits. The current output length measures the current stage. Check that stage's capacity first, then checked addition against the total, then reserve storage. Update the count only on success. Failures use the existing pattern-level path. Use one admission per expansion for independent predicates after selecting candidates, one per retained batch for independent quantifiers and one per productive prefix or pair in ordered scans and indexed joins. A failure stops further work. Do not precharge speculative rows or change visits, predicates, selection, observations or action ordering for accepted inputs.

## Verification

Exercise overflow and unchanged storage on rejection. Compare shallow and long singleton suffixes under default and explicit caps, and compare successful results with the previous implementation. Verify trace interruption, cache reuse, batch isolation and rule errors nested under a Flow decision.
