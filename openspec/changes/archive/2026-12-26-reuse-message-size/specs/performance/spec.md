## ADDED Requirements

### Requirement: Forwarded messages avoid repeated traversal

Flow SHALL skip repeated depth walks and compact encodings when forwarding
an unchanged, successfully measured message or its clones within the
current size limit. Ordinary disposal of a measured message SHALL not
repeat the depth check. Storage SHALL remain bounded per message.

#### Scenario: Forwarding through a parallel group

- **WHEN** an admitted message is fanned out, staged and forwarded unchanged to completion
- **THEN** all branches can use the original measurement while preserving their separate charges
- **AND** a host workload compares different message sizes, fan-out counts, concurrency widths and newly rebuilt outputs
