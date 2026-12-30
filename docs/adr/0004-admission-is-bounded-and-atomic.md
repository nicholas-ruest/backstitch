# ADR-0004: Admission is bounded and atomic

Status: Accepted (2026-12-29)

## Context
Input is untrusted.

## Alternatives considered
Truncating oversize input (silently loses decisions).

## Decision
Reject over 12 sources, 64 KiB each, 2000 lines, 200 decisions; a rejected call changes nothing.

## Consequences and tradeoffs
Long transcripts must be split.

## Validation
`bs-source` rejection test; adversarial browser journey.
