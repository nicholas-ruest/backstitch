# ADR-0001: Rule-based cue extraction, not a language model

Status: Accepted (2026-12-29)

## Context
Handoffs may hold private material and the result must be reproducible and explainable line by line.

## Alternatives considered
A hosted model (better recall; sends text off device, non-deterministic). A bundled model (large download, hard to audit).

## Decision
Fixed English cue rules in `bs-cues`; questions, proposals and negations are excluded.

## Consequences and tradeoffs
Recall is limited: phrasing such as "SSO it is" is missed. The reader can mark any line.

## Validation
`bs-cues` tests; browser journey marks an unread line.
