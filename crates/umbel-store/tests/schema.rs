//! The library's own checks, in SQL, refuse what the data model forbids even if Rust code
//! slipped (tasks T016).

use rusqlite::Connection;
use umbel_store::{Library, Now};

fn now() -> Now {
    Now {
        utc_ms: 1_798_600_000_000,
        tz: "Europe/London".into(),
    }
}

struct Fixture {
    _dir: tempfile::TempDir,
    library: Library,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let (library, _) = Library::open(&dir.path().join("library.db"), &[3; 32], &now()).unwrap();
    let mut fixture = Fixture { _dir: dir, library };
    let me = fixture.library.me();
    let conn = fixture.library.raw_connection();
    conn.execute(
        "INSERT INTO place (id, name, kind, sort, created_by, hlc) VALUES (x'01', 'x', 'room', 0, ?1, 1)",
        [me.as_bytes()],
    )
    .unwrap_err();
    conn.execute(
        "INSERT INTO place (id, name, kind, sort, created_by, hlc)
         VALUES (zeroblob(16), 'Kitchen', 'room', 0, ?1, 1)",
        [me.as_bytes()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO plant (id, name, place_id, created_by, hlc)
         VALUES (randomblob(16), 'Fern', zeroblob(16), ?1, 1)",
        [me.as_bytes()],
    )
    .unwrap();
    fixture
}

fn refuses(conn: &Connection, sql: &str) {
    assert!(conn.execute_batch(sql).is_err(), "should refuse: {sql}");
}

#[test]
fn values_outside_the_data_model_are_refused() {
    let mut f = fixture();
    let me = hex(f.library.me().as_bytes());
    let conn = f.library.raw_connection();
    let plant: Vec<u8> = conn
        .query_row("SELECT id FROM plant", [], |r| r.get(0))
        .unwrap();
    let plant = hex(&plant);

    // Person.is_me: at most one.
    refuses(
        conn,
        "INSERT INTO person (id, display_name, is_me, hlc) VALUES (randomblob(16), 'Two', 1, 1)",
    );
    // Place.name: 1–40 characters, trimmed, unique among places.
    refuses(
        conn,
        &format!(
            "INSERT INTO place (id, name, kind, sort, created_by, hlc) VALUES (randomblob(16), '{}', 'room', 1, {me}, 1)",
            "a".repeat(41)
        ),
    );
    refuses(
        conn,
        &format!(
            "INSERT INTO place (id, name, kind, sort, created_by, hlc) VALUES (randomblob(16), ' Hall', 'room', 1, {me}, 1)"
        ),
    );
    refuses(
        conn,
        &format!(
            "INSERT INTO place (id, name, kind, sort, created_by, hlc) VALUES (randomblob(16), 'kitchen', 'room', 1, {me}, 1)"
        ),
    );
    // Place.kind: rooms only.
    refuses(
        conn,
        &format!(
            "INSERT INTO place (id, name, kind, sort, created_by, hlc) VALUES (randomblob(16), 'Bed', 'bed', 1, {me}, 1)"
        ),
    );
    // Plant.light_group.
    refuses(
        conn,
        &format!("UPDATE plant SET light_group = 'bright' WHERE id = {plant}"),
    );
    // CarePlan: pinned days exactly when pinned, 1–365; one plan per task.
    let plan = |task: &str, mode: &str, days: &str| {
        format!(
            "INSERT INTO care_plan (id, plant_id, task, mode, pinned_days, seasonal, active, started_on, created_by, hlc)
             VALUES (randomblob(16), {plant}, '{task}', '{mode}', {days}, 1, 1, '2027-01-01', {me}, 1)"
        )
    };
    refuses(conn, &plan("water", "pinned", "NULL"));
    refuses(conn, &plan("water", "learned", "7"));
    refuses(conn, &plan("water", "pinned", "366"));
    refuses(conn, &plan("prune", "learned", "NULL"));
    conn.execute_batch(&plan("water", "learned", "NULL"))
        .unwrap();
    refuses(conn, &plan("water", "pinned", "7"));
    // Event: task rules, withdraw needs what it supersedes, valid JSON, never changed.
    let event = |kind: &str, task: &str, supersedes: &str, payload: &str| {
        format!(
            "INSERT INTO event (id, plant_id, task, kind, occurred_at, tz, person_id, supersedes_id, payload)
             VALUES (randomblob(16), {plant}, {task}, '{kind}', 0, 'Europe/London', {me}, {supersedes}, '{payload}')"
        )
    };
    refuses(conn, &event("note", "'water'", "NULL", r#"{"text":"hi"}"#));
    refuses(
        conn,
        &event("check", "NULL", "NULL", r#"{"soil":"dry_enough"}"#),
    );
    refuses(conn, &event("withdraw", "NULL", "NULL", "{}"));
    refuses(conn, &event("done", "'water'", "NULL", "not json"));
    conn.execute_batch(&event("done", "'water'", "NULL", "{}"))
        .unwrap();
    refuses(conn, "UPDATE event SET occurred_at = 1");
    // Setting.key.
    refuses(
        conn,
        "INSERT INTO setting (key, value, hlc) VALUES ('theme', 'dark', 1)",
    );
}

#[test]
fn a_place_with_plants_cant_be_removed_and_deleting_a_plant_cascades() {
    let mut f = fixture();
    let me = hex(f.library.me().as_bytes());
    let conn = f.library.raw_connection();
    refuses(conn, "DELETE FROM place");
    conn.execute_batch(&format!(
        "INSERT INTO care_plan (id, plant_id, task, mode, seasonal, active, started_on, created_by, hlc)
             SELECT randomblob(16), id, 'water', 'learned', 1, 1, '2027-01-01', {me}, 1 FROM plant;
         INSERT INTO event (id, plant_id, task, kind, occurred_at, tz, person_id, payload)
             SELECT randomblob(16), id, 'water', 'done', 0, 'Europe/London', {me}, '{{}}' FROM plant;
         INSERT INTO photo (id, plant_id, taken_at, tz, image, thumb, width, height, created_by, hlc)
             SELECT randomblob(16), id, 0, 'Europe/London', x'00', x'00', 1, 1, {me}, 1 FROM plant;
         DELETE FROM plant;"
    ))
    .unwrap();
    for table in ["care_plan", "event", "photo"] {
        let count: i64 = conn
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0, "{table}");
    }
    conn.execute_batch("DELETE FROM place").unwrap();
}

fn hex(bytes: &[u8]) -> String {
    let digits: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!("x'{digits}'")
}
