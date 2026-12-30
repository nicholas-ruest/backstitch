# ADR-0023: Offset timestamps through AWS smithy-types

Status: Accepted (2026-12-29)

## Context
Chat exports write RFC 3339 instants. The hand-written parser ignored them, and offsets change order.

## Alternatives considered
Hand-rolled offset parsing (error prone). A full time-zone library (guesses zones, larger).

## Decision
Instants with an explicit offset are parsed by `aws-smithy-types`; times without one are not treated as instants.

## Consequences and tradeoffs
One more dependency. Local times with a `T` and no offset carry no ordering evidence.

## Validation
`bs-timeline` offset and rejection test.
