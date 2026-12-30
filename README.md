# 🧵 Backstitch

**Check which decisions in a meeting handoff still stand, and see the line that says so.**

MIT · runs in your browser, nothing uploaded

> **Not released.** Release gates are unmet, so CI fails and nothing is deployed. Run it locally (below).

Handoffs arrive with decisions recapped out of order, replaced choices listed as current, and references to decisions nobody wrote down. Put the chat, notes or call transcript on the desk. Backstitch ties each decision to its line, orders them where the evidence allows, says "unconfirmed" where it does not, and lets you correct it with undo.

![Desktop: transcript with margin notes, decision timeline and the cited passages](docs/assets/desktop.png)

<img src="docs/assets/mobile.png" alt="Phone: selected decision shown with its quoted source" width="320">

**Settle it.** Where the sources cannot say which decision came later, Backstitch asks you, and only about pairs that can still change what is current.

## How it works

| | |
|---|---|
| ![One decision cited from two sources](docs/assets/cite.svg) | ![A replacement moves a decision later](docs/assets/order.svg) |
| ![A referenced decision with no record](docs/assets/missing.svg) | ![Corrections form an undoable log](docs/assets/undo.svg) |

## Enterprise open source

| Project | Maintainer, licence | Pinned | Role and location | Success / rejection tested | Lost without it | Counts? |
|---|---|---|---|---|---|---|
| [smithy-rs](https://github.com/smithy-lang/smithy-rs) `aws-smithy-types` | AWS, Apache-2.0 | 1.10.1 | RFC 3339 instants, `crates/bs-timeline` | offsets converted / bad month and offset-less input refused | ordering of chat-export timestamps | yes |
| [lol_html](https://github.com/cloudflare/lol-html) | Cloudflare, BSD-3-Clause | 3.0.3 @ `9ae5834` | HTML ingestion, `crates/bs-ingest-html` | block text read, script ignored / no-block document refused | HTML exports | no: cooldown |

## Ruvnet open source

| Project | Licence | Pinned | Role and location | Success / rejection tested | Lost without it | Counts? |
|---|---|---|---|---|---|---|
| [ruvector-dag](https://github.com/ruvnet/ruvector) | MIT | 2.3.0 @ `aed07bd` | reliance graph, `crates/bs-graph` | dependents found / cycle refused | stale and circular warnings | no: cooldown |
| [rvf-crypto](https://github.com/ruvnet/ruvector) | MIT OR Apache-2.0 | 0.3.1 @ `74b9f19` | receipts, `crates/bs-provenance` | chain verifies / tamper refused | saved-desk verification | no: cooldown |

Three of each are required. **Eligible: 1 enterprise, 0 Ruvnet.** `python3 -I scripts/gates.py` prints every gate.

## Measured results

**Questions needed to settle a decision** ([preregistration](docs/preregistration-probe.md), 500 synthetic episodes): **threshold missed.**

| | questions |
|---|---|
| Tournament over all decisions | 987 |
| Ask every unordered pair | 482 |
| Tournament over decisions not yet superseded (strongest baseline) | 121 |
| Probe | 121 |

The probe borrows "prune, ask, probe again" from [Farsight](https://arxiv.org/abs/2612.38503) (2026-12-23), but here that reduces to classical max-finding and saves nothing over the strongest baseline. An earlier version of this page compared it with a weaker one; an independent reviewer caught that.

**Unprompted ordering accuracy** ([preregistration](docs/preregistration.md)): threshold **missed**, 371/500 against 359/500 for the handoff as written (10 points required). That claim is withdrawn.

## Independent review

A separate Claude reviewer wrote black-box tests (first 23, later 27) against the promise "never present a replaced decision as current". On first run **15 failed** (for example `Final:` read as a speaker name, "will" merged with "will not", clock times compared across files). Fixes followed; 25 of 27 now pass. Two are known, ignored limits: a topic over 12 decisions cannot be ordered, and a change worded with no shared words ("we will use Postgres" then "switching to DynamoDB") forms a second topic, so both show as current and the app asks what the second replaces. **Do not treat "Current" as verified.** The reviewer also scored the concept 53/100 and judged the 24-crate split largely artificial (10 to 12 would be natural).

## Architecture

```mermaid
flowchart LR
  F[chat · notes · VTT · HTML] --> I[ingest] --> C[cues] --> T[topics + references]
  T --> E[evidence] --> O[exact ordering] --> S[standing + findings] --> P[probe] --> V[reading model]
  L[(correction log)] --> C
  W[workspace + receipts] --- L
  V --> B[TypeScript view]
```

24 Rust crates (judged over-split in review), 11 [bounded contexts](docs/context-map.md), 25 [decision records](docs/adr). Counts: `python3 -I scripts/inventory.py`. Functional source is about 84% Rust; TypeScript only renders and relays; no handwritten JavaScript.

## Run and verify

Needs Rust with `wasm32-unknown-unknown`, `wasm-pack` 0.15.1, `cargo-audit`, Node 22, `xmllint`.

```sh
cd web && npm ci && npx playwright install chromium && npm run wasm && npm run build && npm run preview
./scripts/validate.sh               # engineering then release gates; currently fails at the gates
./scripts/validate.sh engineering   # development subset
```

## Privacy, security, limits

- Files are parsed in the browser. The saved desk lives in `localStorage`; **Clear** removes it.
- Input is bounded and escaped; a rejected input changes nothing. CSP blocks third-party requests.
- Receipts detect accidental edits. They are not signatures and prove no identity.
- English cue rules only. They miss informal agreement; mark those lines yourself.
- A line with "if" or "unless", or one refusing to switch, is not read as a decision. A cancellation worded without a known cue ("scratch that") is missed.
- Decisions phrased differently in two places stay separate. Times have no zones.
- The sample people and product are invented.
