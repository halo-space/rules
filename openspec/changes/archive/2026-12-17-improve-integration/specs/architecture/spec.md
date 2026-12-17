## ADDED Requirements

### Requirement: Independent consumer checks

The workspace SHALL verify local dependencies, the documented registry release and the packaged candidates independently. The halo-flows package SHALL export flows and depend on halo-rules 0.3.

#### Scenario: Registry quick start

- **WHEN** CI exercises the published rules dependency
- **THEN** an independent project runs the README quick start with the documented registry version and no path override

#### Scenario: Packaged quick starts

- **WHEN** both candidates are packaged before upload
- **THEN** independent projects run the packaged README examples using the archives and resolve the Flow dependency to the packaged rules candidate
