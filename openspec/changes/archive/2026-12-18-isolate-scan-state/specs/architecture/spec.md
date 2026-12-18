## ADDED Requirements

### Requirement: Independent scan storage

Ordinary execution SHALL reuse its dense input vector and SHALL NOT hold revisions, tombstones or incremental-only configuration. The experimental matcher SHALL keep revision overflow protection, stable handles and rollback with private bounds for evaluations, frontiers and dependencies.

#### Scenario: Independent memory

- **WHEN** the same facts are used for a scan and an incremental replay
- **THEN** the scan preserves input order without allocating revision slots and the replay retains the original mutation limits

## MODIFIED Requirements

### Requirement: Independent consumer checks

The workspace SHALL verify local dependencies, the documented registry release and the packaged candidates independently. The halo-flows package SHALL export flows and depend on the matching workspace version of halo-rules. Registry examples SHALL reference published releases independently of the local candidate versions.

#### Scenario: Registry quick start

- **WHEN** CI exercises the published rules dependency
- **THEN** an independent project runs the README quick start with the documented registry version and no path override

#### Scenario: Packaged quick starts

- **WHEN** both candidates are packaged before upload
- **THEN** independent projects run the packaged README examples using the archives and resolve the Flow dependency to the packaged rules candidate
