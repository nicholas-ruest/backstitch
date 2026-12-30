# ADR-0006: Transcript cue offsets are not wall-clock time

Status: Accepted (2026-12-29)

## Context
WebVTT times are offsets within one recording.

## Alternatives considered
Treat them as times of day (would order a call before the morning chat).

## Decision
VTT lines carry no `at`; their order is arrival evidence within that file.

## Consequences and tradeoffs
No cross-source time ordering for calls.

## Validation
`bs-ingest-vtt` tests.
