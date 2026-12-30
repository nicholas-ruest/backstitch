# ADR-0008: A pair is certain only if every optimal order agrees

Status: Accepted (2026-12-29)

## Context
A single best order hides ties.

## Alternatives considered
Confidence scores (no calibration data to support them).

## Decision
For each adjacent pair, re-solve with the reverse forced; certain if the cost rises.

## Consequences and tradeoffs
More abstentions, stated to the reader as unconfirmed.

## Validation
`bs-order` tie test; `bs-status`.
