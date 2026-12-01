# Design

`Limits` gains `max_payloads` and `max_vars`. The compiler checks the
payload count once per RuleSet and each rule's var count before
parsing expressions. Both values participate in `CompilationLimits`, so cached
plans compiled under different scope limits never share a cache entry.
