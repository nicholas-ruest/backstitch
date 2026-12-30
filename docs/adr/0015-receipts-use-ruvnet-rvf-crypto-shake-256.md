# ADR-0015: Receipts use Ruvnet rvf-crypto SHAKE-256

Status: Accepted (2026-12-29)

## Context
A saved desk may be edited by hand or damaged.

## Alternatives considered
No integrity check. Signatures (no identity or key to bind to).

## Decision
Hash chain over the command log rooted in the source digest; import recomputes it.

## Consequences and tradeoffs
Detects accidental and naive edits only; anyone can recompute the chain. It is not authentication.

## Validation
`bs-provenance` and `bs-workspace` tamper tests.
