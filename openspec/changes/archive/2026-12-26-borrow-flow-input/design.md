# Owned and borrowed inputs

`run::Input` owns the variables and message used by a session. The small
`run::View` holds only shared references. Its standard conversions allow
hosts to check their existing data without assembling an owned Input.
A message alone borrows empty variables. No unchecked JSON is cloned.

One admission routine reserves a pending branch, validates message and
metadata depth, checks message and buffer bytes, then validates all variable
depths and finally the map size. It returns a session-local buffer on
success and attaches the entry node and step one on error. The buffer
borrows only the plan. Preflight releases it immediately. Execution checks
the actual input afresh, including any changes made after preflight.

Single preflight is synchronous. Batch preflight converts only the next
requested item into an owned Input and borrows it for the same check.
Neither preflight invokes components, runs callbacks or checks options.
Execution still validates width separately before admission.
