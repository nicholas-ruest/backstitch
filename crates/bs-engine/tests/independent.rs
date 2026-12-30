//! Black-box tests of the safety promise, written independently of the unit tests.
//! An ignored test is a known defect: run with `-- --ignored` to reproduce it.
use bs_edit::Command;
use bs_engine::{analyze, Analysis, Decision};
use bs_gaps::Finding;
use bs_kernel::UtteranceId;
use bs_source::{Kind, Source};
use bs_status::Status;
use bs_workspace::Workspace;

fn src(name: &str, kind: Kind, content: &str) -> Source {
    Source {
        name: name.into(),
        kind,
        content: content.into(),
    }
}
fn run(kind: Kind, content: &str) -> Analysis {
    analyze(&[src("a", kind, content)], &[]).unwrap()
}
fn current(a: &Analysis) -> Vec<&Decision> {
    a.decisions
        .iter()
        .filter(|d| d.status == Status::Current)
        .collect()
}
/// No decision presented as current may have this (superseded) text.
fn not_current(a: &Analysis, stale: &str) {
    for d in current(a) {
        assert!(
            !d.text.contains(stale),
            "superseded text is current: {:#?}",
            a.decisions
        );
    }
}
fn id(source: u16, line: u32) -> UtteranceId {
    UtteranceId { source, line }
}

// ---- behaviour that should hold ----

#[test]
fn chat_replacement_makes_the_newer_choice_current() {
    let a = run(Kind::Chat, "Priya: we will host the dashboard on Heroku\nMarco: agreed, lunch at one\nPriya: we will host the dashboard on Fly instead of Heroku");
    not_current(&a, "on Heroku");
    assert!(current(&a).iter().any(|d| d.text.contains("on Fly")));
}

#[test]
fn notes_order_alone_never_names_a_winner() {
    let a = run(
        Kind::Notes,
        "- Decided: retention window is ninety days\n- Decided: retention window is thirty days",
    );
    assert!(current(&a).is_empty(), "{:#?}", a.decisions);
    assert!(a
        .findings
        .iter()
        .any(|f| matches!(f, Finding::Unordered { .. })));
}

#[test]
fn two_untimed_chats_that_disagree_abstain() {
    let a = analyze(
        &[
            src(
                "eng",
                Kind::Chat,
                "Lena: decided the export format is Parquet",
            ),
            src("ops", Kind::Chat, "Omar: decided the export format is Avro"),
        ],
        &[],
    )
    .unwrap();
    assert!(current(&a).is_empty(), "{:#?}", a.decisions);
}

#[test]
fn vtt_questions_and_proposals_do_not_displace_a_decision() {
    let a = run(Kind::Vtt, "WEBVTT\n\n00:00:05.000 --> 00:00:09.000\n<v Ivo>We decided the mobile client uses Flutter\n\n00:12:00.000 --> 00:12:04.000\n<v Sam>Should we switch to Kotlin for the mobile client?\n\n00:13:00.000 --> 00:13:04.000\n<v Sam>What if the mobile client uses Kotlin, agreed?");
    assert_eq!(a.decisions.len(), 1);
}

#[test]
fn html_attributes_scripts_and_comments_are_not_evidence() {
    let a = run(Kind::Html, "<!-- <p>decided: comment</p> --><style>p{}</style><p title='decided: attr'>Decided: invoices are sent weekly</p><script>\"<p>decided: script</p>\"</script>");
    assert_eq!(a.decisions.len(), 1, "{:#?}", a.decisions);
}

#[test]
fn rejected_inputs_leave_the_workspace_identical() {
    let mut w = Workspace::default();
    w.add_source(src("a", Kind::Chat, "Priya: decided the queue is SQS"))
        .unwrap();
    w.apply(Command::Mark {
        id: id(0, 1),
        topic: "queue".into(),
    })
    .unwrap();
    let before = w.export().unwrap();
    assert!(w
        .add_source(src("v", Kind::Vtt, "not a transcript"))
        .is_err());
    assert!(w
        .add_source(src("h", Kind::Html, "<div>nothing</div>"))
        .is_err());
    assert!(w
        .add_source(src("big", Kind::Notes, &"Decided: thing\n".repeat(2001)))
        .is_err());
    assert!(w
        .add_source(src(
            "many",
            Kind::Notes,
            &(0..210)
                .map(|i| format!("Decided: item{i} word{i}\n"))
                .collect::<String>()
        ))
        .is_err());
    assert!(w.apply(Command::Dismiss { id: id(0, 40) }).is_err());
    assert!(w
        .apply(Command::Topic {
            id: id(0, 1),
            topic: "x".repeat(41)
        })
        .is_err());
    assert!(w
        .apply(Command::Pin {
            before: id(0, 1),
            after: id(0, 1)
        })
        .is_err());
    assert_eq!(w.export().unwrap(), before);
}

#[test]
fn every_correction_is_reversible() {
    let mut w = Workspace::default();
    w.add_source(src("n", Kind::Notes, "- Decided: onboarding email goes out on day one\n- Decided: onboarding email goes out on day three\n- Zed likes day two")).unwrap();
    let start = w.analysis().unwrap();
    for c in [
        Command::Pin {
            before: id(0, 1),
            after: id(0, 2),
        },
        Command::Topic {
            id: id(0, 1),
            topic: "growth".into(),
        },
        Command::Dismiss { id: id(0, 2) },
        Command::Mark {
            id: id(0, 3),
            topic: "growth".into(),
        },
        Command::Supply {
            text: "onboarding email is paused".into(),
            topic: "growth".into(),
        },
    ] {
        w.apply(c).unwrap();
    }
    let end = w.analysis().unwrap();
    for _ in 0..5 {
        w.undo().unwrap();
    }
    assert_eq!(w.analysis().unwrap(), start);
    for _ in 0..5 {
        w.redo().unwrap();
    }
    assert_eq!(w.analysis().unwrap(), end);
    assert_eq!(
        Workspace::import(&w.export().unwrap())
            .unwrap()
            .analysis()
            .unwrap(),
        end
    );
}

#[test]
fn a_user_pin_overrides_the_reading() {
    let s = [src(
        "c",
        Kind::Chat,
        "Ana: decided the logo colour is teal\nBo: decided the logo colour is coral",
    )];
    let a = analyze(
        &s,
        &[Command::Pin {
            before: id(0, 2),
            after: id(0, 1),
        }],
    )
    .unwrap();
    assert!(current(&a)[0].text.contains("teal"));
    assert_eq!(current(&a).len(), 1);
}

// ---- attempts to break the safety promise ----

#[test]
#[ignore = "\"not\" is a stop word, so the negation merges into the original"]
fn negated_restatement_is_not_merged_into_the_original() {
    let a = run(
        Kind::Chat,
        "Ana: agreed, we will use Redis\nBo: agreed, we will not use Redis",
    );
    assert_eq!(a.decisions.len(), 2, "{:#?}", a.decisions);
    assert!(current(&a).iter().all(|d| d.text.contains("not")));
}

#[test]
#[ignore = "one-character words are dropped, so 3 and 5 replicas merge"]
fn single_character_values_keep_decisions_apart() {
    let a = run(
        Kind::Chat,
        "Ana: decided we run 3 replicas\nBo: decided we run 5 replicas",
    );
    not_current(&a, "3 replicas");
    assert_eq!(a.decisions.len(), 2);
}

#[test]
#[ignore = "merge compares first sentences only"]
fn a_shared_first_sentence_does_not_hide_the_change() {
    let a = run(
        Kind::Chat,
        "Ana: Decided on the database. Postgres.\nBo: Decided on the database. MySQL.",
    );
    assert_eq!(a.decisions.len(), 2, "{:#?}", a.decisions);
}

#[test]
#[ignore = "cancelled object is dropped from the merge key"]
fn dismissing_one_cancellation_keeps_the_other() {
    let s = [src(
        "c",
        Kind::Chat,
        "Ana: cancel the offsite\nBo: cancel the newsletter",
    )];
    let a = analyze(&s, &[Command::Dismiss { id: id(0, 1) }]).unwrap();
    assert_eq!(a.decisions.len(), 1, "both decisions vanished");
}

#[test]
#[ignore = "\"Final:\" is parsed as a speaker name"]
fn a_line_labelled_final_is_not_lost() {
    let a = run(
        Kind::Chat,
        "decided: the storage engine is Postgres\nFinal: the storage engine is SQLite",
    );
    not_current(&a, "Postgres");
}

#[test]
#[ignore = "replacement edge attaches to the later reaffirmation and outweighs arrival order"]
fn going_back_to_an_old_choice_demotes_the_newer_one() {
    let a = run(Kind::Chat, "Ana: decided the storage engine is SQLite\nBo: going with Postgres instead of SQLite\nAna: decided, SQLite remains the storage engine");
    not_current(&a, "going with Postgres");
}

#[test]
#[ignore = "no cue for \"go back to\""]
fn a_plainly_worded_reversal_is_noticed() {
    let a = run(Kind::Chat, "Ana: decided the release day is Tuesday\nBo: let's go back to Thursday for the release day");
    not_current(&a, "Tuesday");
}

#[test]
#[ignore = "unlinked wording splits the topic, both current"]
fn a_reversal_without_shared_words_is_not_two_current_decisions() {
    let a = run(
        Kind::Chat,
        "Ana: we will use Postgres\nBo: switching to DynamoDB",
    );
    not_current(&a, "Postgres");
}

#[test]
#[ignore = "\"not approved\" matches the \"approved\" cue"]
fn a_rejection_is_not_an_approval() {
    let a = run(Kind::Chat, "Ana: decided the search backend is Meilisearch\nBo: the search backend Algolia was not approved");
    assert_eq!(a.decisions.len(), 1, "{:#?}", a.decisions);
}

#[test]
#[ignore = "clock-only timestamp outweighs arrival order"]
fn a_clock_that_wraps_past_midnight_does_not_reverse_the_chat() {
    let a = run(Kind::Chat, "23:50 Ana: decided the cutover region is Frankfurt\n00:10 Bo: decided the cutover region is Dublin");
    not_current(&a, "Frankfurt");
}

#[test]
#[ignore = "clock-only times compared across files"]
fn clock_times_from_separate_undated_files_are_not_compared() {
    let a = analyze(
        &[
            src(
                "monday",
                Kind::Chat,
                "16:00 Ana: decided the pricing tier is Gold",
            ),
            src(
                "friday",
                Kind::Chat,
                "09:00 Ana: decided the pricing tier is Silver",
            ),
        ],
        &[],
    )
    .unwrap();
    not_current(&a, "Gold");
}

#[test]
#[ignore = "date-only is treated as 00:00"]
fn a_date_without_a_time_is_not_treated_as_midnight() {
    let a = analyze(
        &[
            src(
                "chat",
                Kind::Chat,
                "2026-03-02 09:00 Ana: decided the vendor is Initech",
            ),
            src(
                "minutes",
                Kind::Notes,
                "2026-03-02 Decided the vendor is Globex",
            ),
        ],
        &[],
    )
    .unwrap();
    assert!(current(&a).is_empty(), "{:#?}", a.decisions);
}

#[test]
#[ignore = "later reaffirmation merges into the old mention"]
fn a_later_reaffirmation_in_another_file_is_not_absorbed() {
    let a = analyze(
        &[
            src("march", Kind::Chat, "2026-03-01 10:00 Ana: decided the cache is Memcached\n2026-03-05 10:00 Bo: decided the cache is Redis"),
            src("april", Kind::Chat, "2026-04-09 10:00 Ana: decided the cache is Memcached"),
        ],
        &[],
    )
    .unwrap();
    not_current(&a, "Redis");
}

#[test]
#[ignore = "multi-word topic never matches the phrase"]
fn supplying_a_two_word_missing_decision_clears_the_question() {
    let s = [src(
        "n",
        Kind::Notes,
        "Decided: ship the beta given the vendor review decision",
    )];
    let a = analyze(
        &s,
        &[Command::Supply {
            text: "Legal signed off".into(),
            topic: "vendor review".into(),
        }],
    )
    .unwrap();
    assert!(
        !a.findings
            .iter()
            .any(|f| matches!(f, Finding::Missing { .. })),
        "{:#?}",
        a.findings
    );
}

#[test]
#[ignore = "no receipt covers sources when the log is empty"]
fn edited_source_text_fails_receipt_verification_without_corrections() {
    let mut w = Workspace::default();
    w.add_source(src("a", Kind::Chat, "Priya: decided the queue is SQS"))
        .unwrap();
    assert!(Workspace::import(&w.export().unwrap().replace("SQS", "Kafka")).is_err());
}
