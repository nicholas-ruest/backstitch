# Bounded contexts

`Source → Ingestion → Claims → Topics → References → Evidence → Ordering → Status → Findings → Reading/Publishing`, with Correction and Workspace wrapping the pipeline.

| # | Context | Root / boundary | Invariant | Crates | Boundary to outside |
|---|---|---|---|---|---|
| 1 | **Source registry** | `Vec<Source>` via `admit` | bounded, unique, immutable | bs-source | untrusted files |
| 2 | **Ingestion** | `Utterance` | every line keeps its number | bs-ingest-text, -vtt, -html, bs-timeline | anti-corruption layers, lol_html |
| 3 | **Claim extraction** | `Claim` | questions and proposals are not decisions | bs-cues | none |
| 4 | **Topics and references** | topic assignment, `Reference` | one topic per claim; dangling means missing | bs-topics, bs-reference | none |
| 5 | **Corroboration** | decision group | a return to an old choice is not merged | bs-corroborate | none |
| 6 | **Ordering** | `Solution` | certain only if all optimal orders agree | bs-evidence, bs-order, bs-probe | none |
| 7 | **Standing and findings** | `Status`, `Finding` | current needs certainty; missing content is never invented | bs-status, bs-gaps, bs-graph | ruvector-dag |
| 8 | **Correction** | command log | replayable, bounded | bs-edit | user input |
| 9 | **Workspace** | `Workspace` | accepted state changes only if analysis succeeds; receipts match | bs-workspace, bs-provenance | rvf-crypto, saved files |
| 10 | **Reading and publishing** | `Reading`, handoff text | every entry cites a line; markup escaped | bs-view, bs-handoff | Markdown, browser |
| 11 | **Evaluation** | `Report` | selection and evaluation seeds disjoint | bs-eval | synthetic only |

Domain events are the accepted `Command` values; each is chained into a receipt. There is no repository port beyond export/import because storage is one browser key. The contexts are small, and some are closer to modules than independent models.
