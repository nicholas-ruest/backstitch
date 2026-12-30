# ADR-0017: Local storage only, verified on load

Status: Accepted (2026-12-29)

## Context
Meeting text is private.

## Alternatives considered
Server sync (needs accounts and retention policy).

## Decision
Autosave the export to `localStorage`; on a failed verification show the sample and say why. Clear removes it.

## Consequences and tradeoffs
Anyone with the browser profile can read it. Unreadable saved data is replaced at the next change.

## Validation
Restart and corrupt-storage browser journey.
