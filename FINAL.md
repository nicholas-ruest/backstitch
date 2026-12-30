# Backstitch final receipt: INCOMPLETE, not released (2026-12-29 Toronto)

**Why it was relevant:** meeting handoffs list replaced decisions as current and cite decisions nobody recorded.
**Who would use it:** an engineer or consultant picking up work from chat, notes and call transcripts.
**What it does:** ties each decision to its line, orders decisions where evidence allows, asks you where it does not, and lets every correction be undone.
An independent reviewer scored the concept 53/100, below the 85 required.

## Exact evidence
- Repository (public): https://github.com/nicholas-ruest/backstitch-dream-machine-20261229
- Validated source commit: 5c121953ac442da40af633981c11a0a2157138a1 (later commits add this receipt)
- Hosted run: https://github.com/nicholas-ruest/backstitch-dream-machine-20261229/actions/runs/52664841605 - **failure**, deploy and verify-live skipped
- Artifact 18205945788, sha256:67126f306ff7412b63666674d31f7abf9466b9f3319d0844da3ebfe82d4d1c70 (build, logs, browser traces, screenshots)
- Live demo: none (Pages returns 404). Ledger: not appended. Core Memory outcome: not recorded.
- Command: `./scripts/validate.sh` (exit 1 locally and hosted)
- Screenshots in docs/assets (local captures):
  - desktop.png sha256 34fe3618c7e307b65b2f8b844ae56f234221b931b01ed57499f9548cf006cde7
  - mobile.png sha256 352912edeba5fd00d9a17d149b35e96c027b782f202412eece647b2b2e1be21e
  - mobile-settle.png sha256 430da9b2f98a613901ced44dcb711643ea52344eb798a4a73a495e9ee1a3e957

## Engineering: passed
Formatting, warning-denied Clippy, 73 passed, 2 ignored Rust tests, release build, warning-free docs, unsafe scan, RustSec (unmaintained-crate warnings only), contract drift, SVG XML, strict typecheck, lint, 3 TypeScript tests, production build, production npm audit (dev tooling has advisories), 16 browser journeys across desktop and mobile. 24 crates, 25 ADRs, 11 contexts, about 84% Rust, no handwritten JavaScript.
Workspace packaging was not run as a separate step, so that fixed gate is also unverified.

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

## Independent review
First pass: 15 of 23 black-box tests failed, several presenting a replaced decision as current. Fixed, except two known limits kept as ignored tests (rewording with no shared word; topics over 12 decisions). Second pass found the unfair baseline, a question loop, timestamp errors and loopholes in the gate script; fixed or recorded above. The reviewer has not re-checked those last fixes.

## Other limits and disclosures
- English cue rules only; synthetic sample and benchmarks; no real users tested.
- Superseded evidence that is itself wrong is never questioned; correct it with the order controls.
- Other slots also used the Farsight paper; only one build could count it.
- An over-broad `pkill -f "vite preview"` from this slot may have stopped another slot's local preview server.
- Core Memory tools were unavailable; a previously retrieved, unscreened set of lessons was applied (production-only audit, separate held-out evaluation).
