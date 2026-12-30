# ADR-0007: Exact minimum-violation ordering with a size bound

Status: Accepted (2026-12-29)

## Context
Evidence conflicts, so no topological order may exist.

## Alternatives considered
Sort by timestamp (ignores replacements). Greedy heuristic (cannot say what is certain).

## Decision
Weighted feedback arc set by subset dynamic programme up to 12 decisions per topic; larger topics abstain.

## Consequences and tradeoffs
O(n^2 2^n n). Compared against brute force.

## Validation
`bs-order` brute-force test over 200 random graphs.
