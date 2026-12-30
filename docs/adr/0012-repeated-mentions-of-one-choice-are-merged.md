# ADR-0012: Repeated mentions of one choice are merged

Status: Accepted (2026-12-29)

## Context
Held-out run 1 failed: a recap and its original became two unorderable claims.

## Alternatives considered
Fuzzy similarity (merges opposite choices). No merge (the failure).

## Decision
Merge equal first-sentence choice words in one topic, unless one source returns to it after another choice.

## Consequences and tradeoffs
Recaps phrased differently stay separate.

## Validation
`bs-corroborate` tests; engine two-citation test.
