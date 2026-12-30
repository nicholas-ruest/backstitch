# ADR-0022: Release gates block deployment

Status: Accepted (2026-12-29)

## Context
ADR-0020 let an engineering-only run publish a preview while gates were unmet. That was withdrawn: a public demo would read as delivery.

## Alternatives considered
Keep the report-only job (misleading green). Delete the gates.

## Decision
One validation command runs engineering then gates computed by `scripts/gates.py`; deploy needs it to succeed. Supersedes ADR-0020.

## Consequences and tradeoffs
CI is red and no demo exists until every gate passes.

## Validation
.github/workflows/ci.yml; scripts/gates.py.
