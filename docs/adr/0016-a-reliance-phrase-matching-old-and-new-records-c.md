# ADR-0016: A reliance phrase matching old and new records counts as the live one

Status: Accepted (2026-12-29)

## Context
"The index decision" said after a change means the new one.

## Alternatives considered
Flag any superseded match (false warnings, seen in the first screenshot).

## Decision
Drop a superseded target when a live record matches the same phrase.

## Consequences and tradeoffs
A genuinely stale reliance on a vague phrase is not flagged.

## Validation
`bs-engine` stale test.
