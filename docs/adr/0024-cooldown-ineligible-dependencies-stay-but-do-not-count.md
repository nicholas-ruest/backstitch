# ADR-0024: Cooldown-ineligible dependencies stay but do not count

Status: Accepted (2026-12-29)

## Context
lol_html and both RuVector crates were used by recent successful builds.

## Alternatives considered
Rip them out for novelty (loses working features). Count them anyway (false).

## Decision
Keep what the product needs; `gates.py` excludes them from the integration quota and prints why.

## Consequences and tradeoffs
The quota fails honestly.

## Validation
docs/release.json; docs/cooldowns.json.
