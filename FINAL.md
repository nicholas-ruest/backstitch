# Backstitch final receipt: INCOMPLETE, not released (2026-12-29 Toronto)

**Why it was relevant:** meeting handoffs list replaced decisions as current and cite decisions nobody recorded.
**Who would use it:** an engineer or consultant picking up work from chat, notes and call transcripts.
**What it does:** ties each decision to its line, orders decisions where evidence allows, asks you where it does not, and lets every correction be undone.
An independent reviewer scored the concept 53/100, below the 85 required.

## Exact evidence (independently checked)
- Repository (public, default `main`, MIT, anonymous HTTP 200): https://github.com/nicholas-ruest/backstitch-dream-machine-20261229
- Validated source commit: 968a053cbadb9c35e55ed8082a7a7367565048b6 (later commits add this receipt)
- Hosted run: https://github.com/nicholas-ruest/backstitch-dream-machine-20261229/actions/runs/52667286673 - **failure** at the release gates; deploy and verify-live skipped
- Artifact 18206596813, sha256:e64d9c5b0c4c1c7eb33ff312959a2d8ad61967239158fd7830fb463bc989ec0e
- Live demo: none (Pages returns 404). No deployed-browser journey was possible. Ledger: not appended. Core Memory outcome: not recorded.
- Command: `./scripts/validate.sh` (exit 1 locally and hosted)
- Screenshots in docs/assets (local captures, inspected; no UI code changed since):
  - desktop.png sha256 34fe3618c7e307b65b2f8b844ae56f234221b931b01ed57499f9548cf006cde7
  - mobile.png sha256 352912edeba5fd00d9a17d149b35e96c027b782f202412eece647b2b2e1be21e
  - mobile-settle.png sha256 430da9b2f98a613901ced44dcb711643ea52344eb798a4a73a495e9ee1a3e957
- Browser traces from the hosted run are inside the artifact, not committed to the repository.

## Found and fixed in this verification
- "we decided not to switch to Rabbit instead of Kafka" was shown as the current decision, replacing Kafka. So was "if it fails we will switch to Rabbit instead of Kafka". Such lines are now not read as decisions; regression test and ADR-0001 amendment added.
- Workspace packaging was a missing fixed gate. It is now in `validate.sh` and passes locally and hosted (`publish = false` was removed to allow it; nothing was published).

## Engineering: passed
Formatting, warning-denied Clippy, 74 passed and 2 ignored Rust tests, release build, workspace packaging, warning-free docs, unsafe scan, RustSec, contract drift, SVG XML, strict typecheck, lint, 3 TypeScript tests, production build, production npm audit, 16 browser journeys across desktop and mobile. 24 crates, 25 ADRs, 11 contexts, about 84% Rust. The only JavaScript file is `web/eslint.config.js` (tool config).

## Release gates: 7 failed
1. Enterprise integrations 1/3 eligible (aws-smithy-types). lol_html is in cooldown.
2. Ruvnet integrations 0/3 eligible. Both used crates come from ruvnet/RuVector, in cooldown.
3. Frontier threshold: probe 121 questions vs 121 for the strongest baseline on 500 episodes.
4. Discovery breadth (15 enterprise, 8 Ruvnet, 3 concepts) not done.
5. Novelty search not recorded.
6. Concept score 53/100.
7. Reviewer judges the 24-crate split largely artificial (10 to 12 natural).

## Frontier mechanism and held-out results
- Probe-and-prune adapted from arXiv:2612.38503v1 (2026-12-23); no code used. **No saving over the strongest baseline.** An earlier 121 vs 987 comparison used a weaker baseline and is withdrawn.
- Ordering accuracy: run 1 97/500 vs 360; run 2 371 vs 359 (10 points required). Withdrawn. When a current decision was asserted it was wrong 0 of 371 times, on synthetic data.

## Recovery attempted and not achieved
- Integrations: not changed. No swap would reach 3 and 3. `wifi-densepose-worldgraph` and `rucelium-notary` are environmental-sensing libraries; bending this product around them would be a token integration.
- Frontier: no replacement was preregistered. The current metric cannot be beaten by any method: finding the latest of k unordered candidates needs at least k-1 comparisons, which the baseline already achieves. A new attempt needs a different task and a new holdout, and was not done.
- Discovery, novelty search, concept re-score and crate consolidation: not done.

## Independent review
First pass: 15 of 23 black-box tests failed, several presenting a replaced decision as current. Fixed, except two known limits kept as ignored tests (rewording with no shared word; topics over 12 decisions). Second pass found the unfair baseline, a question loop, timestamp errors and loopholes in the gate script. This verification added the two findings above; it spot-checked timestamps but did not exhaustively re-check the second-pass fixes or the gate script.

## Other limits and disclosures
- English cue rules only; synthetic sample and benchmarks; no real users tested.
- Real decisions containing "if" or "unless" must now be marked by hand. A cancellation such as "scratch that" is still missed, as is other refusal wording.
- A chat line with an impossible time (99:99) is read with the time and speaker left in its text.
- Four release gates are self-attested flags in `docs/release.json`; they are false, but the script cannot verify them.
- Superseded evidence that is itself wrong is never questioned; correct it with the order controls.
- Other slots also used the Farsight paper; only one build could count it.
- An over-broad `pkill -f "vite preview"` from this slot may have stopped another slot's local preview server.
- Core Memory tools were unavailable. The retrieved, unscreened lessons in the run's `core-guidance.json` were reviewed; production-only audit and held-out evaluation were applied.
