# ADR-0002: All domain logic in Rust/WASM with no script fallback

Status: Accepted (2026-12-29)

## Context
Two implementations of ordering rules would drift.

## Alternatives considered
Rust service (needs hosting and upload). TypeScript logic (violates one-source rule).

## Decision
The browser calls a `Session` exported by `bs-wasm`. If WASM fails to load the page says so.

## Consequences and tradeoffs
746 KB WASM download. No server to run.

## Validation
`bs-wasm` boundary test; `web/src/main.ts` start failure path.
