//! Recorded histories with exact expected dates (tasks T060; research R4). Each file in
//! `tests/histories/` is a plan, its events in order, and what the schedule must be after
//! the first `after` events.

mod common;

use common::*;
use serde::Deserialize;
use umbel_core::model::{ChangeWhat, Mode, Soil, Symptom};
use umbel_core::model::{Confidence, EventKind, Payload};
use umbel_core::schedule::{effective, schedule};

#[derive(Deserialize)]
struct History {
    plan: Plan,
    events: Vec<Step>,
    expect: Vec<Expect>,
}

#[derive(Deserialize)]
struct Plan {
    mode: String,
    pinned_days: Option<u32>,
    started_on: String,
}

#[derive(Deserialize)]
struct Step {
    on: String,
    kind: String,
    soil: Option<String>,
    #[serde(default)]
    symptoms: Vec<String>,
    until: Option<String>,
    what: Option<String>,
}

#[derive(Deserialize)]
struct Expect {
    after: usize,
    today: String,
    next: String,
    rhythm: f64,
    confidence: String,
}

fn run(name: &str, text: &str) {
    let history: History = serde_json::from_str(text).unwrap_or_else(|e| panic!("{name}: {e}"));
    let mut plan = water(&history.plan.started_on);
    if history.plan.mode == "pinned" {
        plan.mode = Mode::Pinned;
        plan.pinned_days = history.plan.pinned_days;
    }
    for expect in &history.expect {
        let mut log = Log::new();
        for step in &history.events[..expect.after] {
            match step.kind.as_str() {
                "done" => {
                    log.watered(&step.on);
                }
                "check" => {
                    let soil = Soil::parse(step.soil.as_deref().unwrap()).unwrap();
                    let symptoms: Vec<Symptom> = step
                        .symptoms
                        .iter()
                        .map(|s| Symptom::parse(s).unwrap())
                        .collect();
                    log.checked_with(&step.on, soil, &symptoms);
                }
                "snooze" => {
                    log.snoozed(&step.on, step.until.as_deref().unwrap());
                }
                "skip" => {
                    log.skipped(&step.on);
                }
                "change" => {
                    let what = ChangeWhat::parse(step.what.as_deref().unwrap()).unwrap();
                    log.push(
                        EventKind::Change,
                        None,
                        &step.on,
                        Payload::Change {
                            what,
                            to_place_id: None,
                        },
                    );
                }
                other => panic!("{name}: unknown kind {other}"),
            }
        }
        let s = schedule(&plan, &effective(&log.events), &entry(), day(&expect.today)).unwrap();
        let at = format!("{name} after {} events, on {}", expect.after, expect.today);
        assert_eq!(s.next_check_on, day(&expect.next), "{at}: next");
        assert!(
            (s.rhythm_days - expect.rhythm).abs() < 1e-9,
            "{at}: rhythm {}",
            s.rhythm_days
        );
        assert_eq!(
            s.confidence,
            Confidence::parse(&expect.confidence).unwrap(),
            "{at}: confidence"
        );
    }
}

#[test]
fn recorded_histories() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/histories");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    assert!(files.len() >= 7, "every history in tasks T060");
    for path in files {
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        run(&name, &std::fs::read_to_string(&path).unwrap());
    }
}

/// The chart shows each watering, each check and the window expected after each watering.
#[test]
fn chart_from_a_history() {
    use umbel_core::chart::chart;
    let mut log = Log::new();
    log.watered("2027-01-01");
    log.checked("2027-01-05", Soil::StillDamp);
    log.checked("2027-01-07", Soil::StillDamp);
    log.checked("2027-01-09", Soil::DryEnough);
    log.watered("2027-01-09");
    let c = chart(
        &water("2027-01-01"),
        &effective(&log.events),
        &entry(),
        day("2027-01-12"),
        30,
        None,
    );
    assert_eq!(c.waterings, vec![day("2027-01-01"), day("2027-01-09")]);
    assert_eq!(c.checks.len(), 3);
    assert_eq!(c.windows.len(), 2);
    assert!(c.windows[0].first_guess);
    assert_eq!(
        (c.windows[0].from, c.windows[0].to),
        (day("2027-01-04"), day("2027-01-06"))
    );
    assert!(!c.windows[1].first_guess);
    assert_eq!(
        (c.windows[1].from, c.windows[1].to),
        (day("2027-01-14"), day("2027-01-16"))
    );
}
