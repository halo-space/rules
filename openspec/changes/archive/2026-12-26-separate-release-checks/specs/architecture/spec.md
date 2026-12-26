## MODIFIED Requirements

### Requirement: Independent consumer checks

The workspace SHALL verify local dependencies, the documented registry release and the packaged candidates independently. The halo-flows package SHALL export flows and depend on the matching workspace version of halo-rules. The registry dependency blocks SHALL pin the matching release versions. Before upload, the packaged examples SHALL use the candidate archives. After upload, registry examples SHALL run against crates.io independently of local sources and archives.

#### Scenario: Registry quick start

- **WHEN** CI exercises the published rules dependency
- **THEN** an independent project runs the README quick start with the documented registry version and no path override

#### Scenario: Packaged quick starts

- **WHEN** both candidates are packaged before upload
- **THEN** independent projects run both the source and registry README examples using the archives and resolve the Flow dependency to the packaged rules candidate
