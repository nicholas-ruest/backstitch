# ADR-0021: Ask only the questions that can change the answer

Status: Accepted (2026-12-29)

## Context
Unordered decisions need a person. Asking about every unordered pair wastes their time. Farsight (arXiv 2612.38503, 2026-12-23) computes only unknown values that can still change a query result.

## Alternatives considered
Ask every unordered pair (482 questions over 500 held-out episodes). Champion tournament over all decisions (987; always correct). Guess the last listed (no questions, wrong when notes are shuffled).

## Decision
`bs-probe` pairs two decisions that are not certainly superseded, records the answer as an ordinary pin, and probes again.

## Consequences and tradeoffs
k open candidates need k-1 answers. Correctness assumes the answers and the certain evidence are true. Max-finding among undominated items is classical; only the adaptation is claimed. Held out: 121 questions, 500/500 settled correctly.

## Validation
`bs-probe` tests; docs/preregistration-probe.md; browser journey.
