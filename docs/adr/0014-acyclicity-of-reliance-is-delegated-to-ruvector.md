# ADR-0014: Acyclicity of reliance is delegated to ruvector-dag

Status: Accepted (2026-12-29)

## Context
Circular reliance is a finding, and dependents must be reachable.

## Alternatives considered
Hand-written DFS (duplicate of a maintained graph).

## Decision
`bs-graph` builds a `QueryDag`; rejected edges become Circular findings; descendants drive stale warnings.

## Consequences and tradeoffs
Pulls `ruvector-core` and an unmaintained `chrono` (RUSTSEC-2026-0543, warning).

## Validation
`bs-graph` cycle test.
