# ADR-0019: Presentation model is produced in Rust

Status: Accepted (2026-12-29)

## Context
Wording about certainty is a domain statement.

## Alternatives considered
Compose sentences in TypeScript.

## Decision
`bs-view` returns margin notes, link phrases and questions; TypeScript renders them.

## Consequences and tradeoffs
Copy changes need a WASM rebuild.

## Validation
`bs-view` test; contract sample diff.
