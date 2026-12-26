## ADDED Requirements

### Requirement: Mixed predicates bound temporary results by candidate count
The matcher SHALL retain at most one Alpha progress record per reached candidate
within a mixed stage and none when there is only one prefix. It SHALL preserve
ordered predicate evaluation, first errors, visits and host calls.

#### Scenario: A later prefix advances further
- GIVEN an Alpha passes and a Join stops the first prefix
- WHEN another prefix passes that Join for the same candidate
- THEN the earlier Alpha is reused and a newly reached Alpha runs once

#### Scenario: A cached rejection follows a failing Join
- GIVEN a prefix reached an Alpha that rejected a candidate
- WHEN an earlier Join for the same candidate raises an error on the next prefix
- THEN that error is returned before the cached rejection can be used

#### Scenario: A single prefix scans unique candidates
- GIVEN one prefix and a scan or lookup bucket
- WHEN the stage checks mixed predicates
- THEN it allocates no Alpha cache entries and stops at the normal short circuit
