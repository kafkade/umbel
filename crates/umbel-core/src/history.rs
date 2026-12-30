//! The care log (spec FR-024, FR-025): every event newest first, corrections shown as
//! such. A correction withdraws the original and, optionally, adds a replacement in the
//! same session; undoing an action withdraws it with no session, and it leaves the log.

use crate::ids::Id;
use crate::model::{Event, EventKind, Payload, Task};
use crate::schedule::withdrawn;
use crate::time::LocalDate;

/// What became of a log entry.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Current,
    /// Corrected: the replacement's id and day, when there is one.
    Corrected {
        to: Id,
        on: LocalDate,
    },
    Removed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LogEntry {
    pub event_id: Id,
    pub on: LocalDate,
    pub kind: EventKind,
    pub task: Option<Task>,
    pub payload: Payload,
    pub status: Status,
}

/// The log, newest first: up to `limit` entries before `before` (an event id), for paging.
pub fn log(events: &[Event], before: Option<Id>, limit: usize) -> Vec<LogEntry> {
    let dead = withdrawn(events);
    let day = |e: &Event| LocalDate::at(e.occurred_at, &e.tz).ok();
    let mut entries: Vec<LogEntry> = Vec::new();
    for e in events.iter().filter(|e| e.kind != EventKind::Withdraw) {
        let Some(on) = day(e) else { continue };
        let status = if dead.contains(&e.id) {
            // The standing withdrawal of this event says how it went.
            let by = events.iter().rev().find(|w| {
                w.kind == EventKind::Withdraw
                    && w.supersedes_id == Some(e.id)
                    && !dead.contains(&w.id)
            });
            match by.and_then(|w| w.session_id) {
                None => continue,
                Some(session) => {
                    let replacement = events.iter().find(|r| {
                        r.kind != EventKind::Withdraw
                            && r.session_id == Some(session)
                            && r.id != e.id
                    });
                    match replacement.and_then(|r| day(r).map(|on| (r.id, on))) {
                        Some((to, on)) => Status::Corrected { to, on },
                        None => Status::Removed,
                    }
                }
            }
        } else {
            Status::Current
        };
        entries.push(LogEntry {
            event_id: e.id,
            on,
            kind: e.kind,
            task: e.task,
            payload: e.payload.clone(),
            status,
        });
    }
    // Newest first: by day, then by the log's own order.
    entries.reverse();
    entries.sort_by_key(|e| std::cmp::Reverse(e.on));
    let start = before
        .and_then(|id| entries.iter().position(|e| e.event_id == id).map(|i| i + 1))
        .unwrap_or(0);
    entries.into_iter().skip(start).take(limit).collect()
}
