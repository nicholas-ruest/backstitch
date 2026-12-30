# ADR-0005: HTML is read with Cloudflare lol_html, text of p, li and td only

Status: Accepted (2026-12-29)

## Context
Exports carry scripts and attributes that must never become evidence.

## Alternatives considered
Regex stripping (fragile). A full DOM parser (larger).

## Decision
Stream tokenize; collect block text; decode a small entity set.

## Consequences and tradeoffs
Text outside those elements is ignored and the input is rejected if none is found.

## Validation
`bs-ingest-html` script-exclusion test.
