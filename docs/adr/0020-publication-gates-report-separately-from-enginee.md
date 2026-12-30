# ADR-0020: Publication gates report separately from engineering

Status: Superseded by ADR-0022 (2026-12-29)

## Context
The contract gates are not met, and hiding that or blocking the preview would both mislead.

## Alternatives considered
One red pipeline with no demo. Removing the gates.

## Decision
Engineering failures block deploy; gate failures are written to the run summary as NOT ELIGIBLE.

## Consequences and tradeoffs
A green run does not mean the build counts as delivered.

## Validation
.github/workflows/ci.yml; scripts/validate.sh.
