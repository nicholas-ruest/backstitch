# ADR-0010: Corrections are an append-only command log

Status: Accepted (2026-12-29)

## Context
Edits must be reversible and auditable.

## Alternatives considered
Mutating the analysis (no undo, drifts from sources).

## Decision
`bs-edit` commands replayed over sources; undo truncates, redo re-appends.

## Consequences and tradeoffs
Log capped at 500.

## Validation
`bs-workspace` undo/redo test; browser journey.
