# Probe benchmark preregistration (written before any probe code, 2026-12-29)

Method: adaptation of the probe-and-prune loop in Colaco et al., "Farsight" (arXiv:2612.38503v1, 2026-12-23, CC BY 4.0). No Farsight code is used.

- Task: settle the latest decision of a topic by asking an oracle "which of these two came later?".
- Candidate: ask only pairs whose answer can still change which decision is current.
- Strongest baseline: champion tournament over every decision of the topic (n-1 questions, always correct). Also reported: asking every pair the evidence leaves unordered (the paper's full-enrichment analogue).
- Data: `bs-eval` synthetic episodes, seeds 30_001..=30_500, not used for anything before. Development uses seeds 1..=200.
- Threshold: at least 30% fewer total questions than the strongest baseline, AND the settled decision equals the truth in 100% of episodes. Run once on the evaluation seeds.
- Non-claims: synthetic data by the same builder; max-finding among undominated candidates is classical. The claim is only about this adaptation.

## Result (run once; one earlier attempt stopped at compile time and produced no result)
`ProbeReport { episodes: 500, candidate: 121, tournament: 987, unordered_pairs: 482, correct: 500 } passes=true`

## Amendment after independent review: FAILED
The "strongest baseline" above was not the strongest. A champion tournament over only the not-yet-superseded decisions is exactly the probe. Re-run on the same seeds with that baseline (a stricter change made after seeing results): probe 121, pruned tournament 121, saving 0%. The 87.7% figure measured the engine's existing pruning, not the Farsight-derived step. The frontier gate fails.
