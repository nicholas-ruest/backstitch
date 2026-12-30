# 🧵 Backstitch

**Check which decisions in a meeting handoff still stand, and see the line that says so.**

[Open the live preview](https://nicholas-ruest.github.io/backstitch-dream-machine-20261229/) · MIT · runs in your browser, nothing uploaded

> Preview, not a certified delivery. The publication gates below are **not met**.

Handoffs arrive with decisions recapped out of order, replaced choices listed as current, and references to decisions nobody wrote down. Put the chat, notes or call transcript on the desk. Backstitch ties each decision to its line, orders them where the evidence allows, says "unconfirmed" where it does not, and lets you correct it with undo.

![Desktop: transcript with margin notes, decision timeline and the cited passages](docs/assets/desktop.png)

<img src="docs/assets/mobile.png" alt="Phone: selected decision shown with its quoted source" width="320">

## How it works

| | |
|---|---|
| ![One decision cited from two sources](docs/assets/cite.svg) | ![A replacement moves a decision later](docs/assets/order.svg) |
| ![A referenced decision with no record](docs/assets/missing.svg) | ![Corrections form an undoable log](docs/assets/undo.svg) |

## Enterprise open source

| Project | Maintainer, licence | Pinned | Role and location | Success / rejection tested | Lost without it |
|---|---|---|---|---|---|
| [lol_html](https://github.com/cloudflare/lol-html) | Cloudflare, BSD-3-Clause | 3.0.3 @ `9ae5834` | HTML export ingestion, `crates/bs-ingest-html` | block text read, script ignored / no-block document rejected | HTML exports cannot be added |

## Ruvnet open source

| Project | Licence | Pinned | Role and location | Success / rejection tested | Lost without it |
|---|---|---|---|---|---|
| [ruvector-dag](https://github.com/ruvnet/ruvector) | MIT | 2.3.0 @ `aed07bd` | reliance graph, `crates/bs-graph` | transitive dependents / cycle rejected | stale and circular warnings |
| [rvf-crypto](https://github.com/ruvnet/ruvector) | MIT OR Apache-2.0 | 0.3.1 @ `74b9f19` | SHAKE-256 receipts, `crates/bs-provenance` | chain verifies / tamper rejected | saved desks load unchecked |

The contract asks for three of each. This build has **one enterprise and two Ruvnet** integrations.

## Measured result: threshold missed

On synthetic chains authored for this repo (500 held-out episodes, [preregistration](docs/preregistration.md)):

| | latest decision correct |
|---|---|
| Handoff as written | 359 |
| Timestamp sort | 266 |
| Backstitch | 371 (+2.4 points; 10 required) |

When Backstitch named a current decision it was wrong 0 of 371 times; it declined the other 129. The first run failed outright (97/500) and led to two fixes (ADR-0012, 0013). This is not evidence of accuracy on real meetings.

The ordering method is an exact weighted feedback-arc-set programme, O(n² 2ⁿ n), up to 12 decisions per topic. It is **not** a same-week frontier method; none was found.

## Independent review

A separate Claude reviewer wrote 23 black-box tests against the promise "never present a replaced decision as current". On first run **15 failed** (for example `Final:` read as a speaker name, "will" merged with "will not", clock times compared across files). Fixes followed; 22 now pass. One is a known, ignored limit: a change worded with no shared words ("we will use Postgres" then "switching to DynamoDB") forms a second topic, so both show as current and the app asks what the second replaces. **Do not treat "Current" as verified.** The held-out numbers above were unchanged by these fixes.

## Architecture

```mermaid
flowchart LR
  F[chat · notes · VTT · HTML] --> I[ingest] --> C[cues] --> T[topics + references]
  T --> E[evidence] --> O[exact ordering] --> S[standing + findings] --> V[reading model]
  L[(correction log)] --> C
  W[workspace + receipts] --- L
  V --> B[TypeScript view]
```

23 Rust crates, 11 [bounded contexts](docs/context-map.md), 20 [decision records](docs/adr) (contract asks 25). Counts: `python3 -I scripts/inventory.py`. Functional source is about 84% Rust; TypeScript only renders and relays; no handwritten JavaScript.

## Run and verify

Needs Rust with `wasm32-unknown-unknown`, `wasm-pack` 0.15.1, `cargo-audit`, Node 22, `xmllint`.

```sh
cd web && npm ci && npx playwright install chromium && npm run wasm && npm run build && npm run preview
./scripts/validate.sh engineering   # must pass to deploy
./scripts/validate.sh gates         # publication eligibility; currently fails
```

## Privacy, security, limits

- Files are parsed in the browser. The saved desk lives in `localStorage`; **Clear** removes it.
- Input is bounded and escaped; a rejected input changes nothing. CSP blocks third-party requests.
- Receipts detect accidental edits. They are not signatures and prove no identity.
- English cue rules only. They miss informal agreement; mark those lines yourself.
- Decisions phrased differently in two places stay separate. Times have no zones.
- The sample people and product are invented.
