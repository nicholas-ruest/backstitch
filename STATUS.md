# Backstitch status (2026-12-29 Toronto): NOT RELEASED

- Product: reading workspace with margin notes, timeline, reversible edits, "Settle it" questions.
- Probe benchmark (held out, run once): PASS, 121 vs 987 questions, 500/500.
- Ordering accuracy benchmark: FAILED twice (97/500, then 371 vs 359); claim withdrawn.
- Unmet gates: enterprise integrations 1/3, ruvnet 0/3 (cooldowns), discovery breadth, novelty search, concept score.
- CI runs the full validation and fails at those gates. No deployment. No ledger entry.
- Note: an earlier broad `pkill -f "vite preview"` from this slot may have stopped another slot's local preview server.
