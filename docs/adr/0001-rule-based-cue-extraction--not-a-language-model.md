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

## Amendment 2026-12-29: conditional and refused switches
Independent probing showed "we decided not to switch to Rabbit instead of Kafka" and "if it fails we will switch" presented as the current decision. Lines containing "if" or "unless", or a refusal to switch, now yield no claim. Tradeoff: some real decisions containing "if" must be marked by hand; abstaining is preferred to replacing a standing decision. Evidence: `a_refused_or_conditional_switch_keeps_the_earlier_decision` in `crates/bs-engine/tests/independent.rs`. Not covered: other phrasings of refusal or cancellation.
