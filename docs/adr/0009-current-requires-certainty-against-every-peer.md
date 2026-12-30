# ADR-0009: Current requires certainty against every peer

Status: Accepted (2026-12-29)

## Context
Naming a replaced decision as current is the costly error.

## Alternatives considered
Show the last in the chosen order (always answers, sometimes wrong).

## Decision
`Contested` status unless all peers are certainly earlier.

## Consequences and tradeoffs
Held-out run 2: 0 wrong of 371 assertions, 129 abstentions.

## Validation
`bs-status` test; docs/preregistration.md.
