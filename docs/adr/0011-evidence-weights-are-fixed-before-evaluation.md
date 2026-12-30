# ADR-0011: Evidence weights are fixed before evaluation

Status: Accepted (2026-12-29)

## Context
Tuning on evaluation data would overstate accuracy.

## Alternatives considered
Learned weights (no real labelled data).

## Decision
Notes order 1, arrival 4, timestamp 6, reliance 8, replacement 10, user pin 1000.

## Consequences and tradeoffs
Weights are judgement, not fitted.

## Validation
`bs-evidence` ordering test.
