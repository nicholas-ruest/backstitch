# Backstitch status (2026-12-29 Toronto): NOT RELEASED

- Product: reading workspace with margin notes, timeline, reversible edits, "Settle it" questions.
- Probe benchmark: FAILED against the strongest baseline (121 vs 121). The earlier "121 vs 987" used a weaker baseline.
- Ordering accuracy benchmark: FAILED twice (97/500, then 371 vs 359); claim withdrawn.
- Unmet gates: enterprise integrations 1/3, ruvnet 0/3 (cooldowns), frontier threshold, discovery breadth, novelty search, concept score (53/100), crate substance.
- CI runs the full validation and fails at those gates. No deployment. No ledger entry.
- Verification fixed two wrong-current-decision bugs (refused and conditional switches) and added the packaging gate. See FINAL.md.
- Note: an earlier broad `pkill -f "vite preview"` from this slot may have stopped another slot's local preview server.
