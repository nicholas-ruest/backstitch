# ADR-0003: Line identity is source index plus line number

Status: Accepted (2026-12-29)

## Context
Citations must survive re-analysis and export.

## Alternatives considered
Content hashes (collide for repeated lines). Random ids (not reproducible).

## Decision
`UtteranceId { source, line }`; sources are immutable once admitted.

## Consequences and tradeoffs
Sources cannot be edited in place; add a corrected source instead.

## Validation
`bs-ingest-text` keeps numbers across blank lines.
