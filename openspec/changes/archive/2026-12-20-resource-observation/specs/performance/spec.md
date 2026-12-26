## ADDED Requirements

### Requirement: Host observations use one versioned envelope

The resource measurement tool SHALL emit one versioned JSON envelope with
producer metadata, measurement configuration, normalized workload runs and
host process measurements. Rule and Flow runs SHALL use the same metric shape.

#### Scenario: A host stores observations from both runtimes

- **WHEN** the host runs the resource measurement command
- **THEN** the report contains `schema`, `tool`, `measure`, `runs` and `host`
- **AND** each run contains latency percentiles, allocation counts and peak
  allocation bytes under the same field groups

### Requirement: Invalid observations fail at the host boundary

The host wrapper SHALL validate required fields, types, non-negative values and
the declared sample count before adding RSS or printing a report. It SHALL
return a non-zero status for an invalid benchmark payload.

#### Scenario: A benchmark emits a partial payload

- **WHEN** a required run or metric is missing
- **THEN** the host wrapper rejects the payload without emitting a resource
  observation

### Requirement: Runtime monitoring remains external

The observation envelope and validation SHALL live under `ci/` and SHALL not
add counters, RSS sampling, exporters or observation state to the rules or Flow
runtime APIs.

#### Scenario: A normal consumer builds the libraries

- **WHEN** a consumer uses the published crates without the measurement tool
- **THEN** no resource observation type or monitoring dependency is required
