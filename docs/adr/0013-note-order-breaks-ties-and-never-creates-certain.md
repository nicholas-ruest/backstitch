# ADR-0013: Note order breaks ties and never creates certainty

Status: Accepted (2026-12-29)

## Context
Curated notes regroup by subject, so their order is not time order.

## Alternatives considered
Ignore notes order (loses a weak hint). Equal weighting (false certainty, seen in run 1).

## Decision
Solve once with all evidence (strong scaled by 1000) and once without note order for certainty.

## Consequences and tradeoffs
Notes-only handoffs show order as unconfirmed.

## Validation
Sample ranking thread; `bs-engine` tests.
