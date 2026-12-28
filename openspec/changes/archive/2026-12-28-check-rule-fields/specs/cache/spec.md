## ADDED Requirements

### Requirement: Field declarations stay outside the plan cache

A compiler configured with host fields SHALL bypass cache lookup and
publication. A compiler without fields SHALL retain the existing cache path.

#### Scenario: Hosts share a cache

- **WHEN** a dynamic compiler has cached a definition and a configured compiler validates the same input
- **THEN** a cached plan cannot suppress a field error or alter shared entries or recency
- **AND** successful checked builds leave the cache unchanged as well
