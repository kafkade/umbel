-- umbel's library, step 1 (specs/001-v1-daily-care/data-model.md "The person's library").
-- Released steps never change; a later change is a new step.

CREATE TABLE person (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    display_name TEXT NOT NULL
        CHECK (length(display_name) BETWEEN 1 AND 60 AND display_name = trim(display_name)),
    is_me INTEGER NOT NULL CHECK (is_me IN (0, 1)),
    hlc INTEGER NOT NULL
) WITHOUT ROWID;

-- At most one local person; the library makes sure there is one.
CREATE UNIQUE INDEX person_me ON person (is_me) WHERE is_me = 1;

CREATE TABLE place (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 40 AND name = trim(name)),
    kind TEXT NOT NULL CHECK (kind IN ('room')),
    sort INTEGER NOT NULL,
    archived_at INTEGER,
    created_by BLOB NOT NULL REFERENCES person (id),
    hlc INTEGER NOT NULL
) WITHOUT ROWID;

CREATE UNIQUE INDEX place_name ON place (name COLLATE NOCASE) WHERE archived_at IS NULL;

CREATE TABLE plant (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 60 AND name = trim(name)),
    -- No cascade: a place can't be removed while any plant is in it (FR-003).
    place_id BLOB NOT NULL REFERENCES place (id),
    species_id TEXT CHECK (species_id IS NULL OR length(species_id) > 0),
    cover_photo_id BLOB REFERENCES photo (id) ON DELETE SET NULL,
    light_group TEXT CHECK (light_group IS NULL OR light_group IN ('low', 'medium', 'high')),
    notes TEXT CHECK (notes IS NULL OR length(trim(notes)) > 0),
    archived_at INTEGER,
    created_by BLOB NOT NULL REFERENCES person (id),
    hlc INTEGER NOT NULL
) WITHOUT ROWID;

CREATE INDEX plant_place ON plant (place_id);

CREATE TABLE care_plan (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    plant_id BLOB NOT NULL REFERENCES plant (id) ON DELETE CASCADE,
    task TEXT NOT NULL CHECK (task IN ('water', 'fertilise', 'root_check', 'rotate', 'mist')),
    mode TEXT NOT NULL CHECK (mode IN ('learned', 'pinned')),
    pinned_days INTEGER CHECK (pinned_days IS NULL OR pinned_days BETWEEN 1 AND 365),
    dryness_target TEXT
        CHECK (dryness_target IS NULL OR dryness_target IN ('top', 'half', 'full')),
    seasonal INTEGER NOT NULL CHECK (seasonal IN (0, 1)),
    active INTEGER NOT NULL CHECK (active IN (0, 1)),
    started_on TEXT NOT NULL CHECK (started_on GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]'),
    created_by BLOB NOT NULL REFERENCES person (id),
    hlc INTEGER NOT NULL,
    UNIQUE (plant_id, task),
    CHECK ((mode = 'pinned') = (pinned_days IS NOT NULL))
) WITHOUT ROWID;

CREATE TABLE event (
    -- UUIDv7: the order of the log.
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    plant_id BLOB NOT NULL REFERENCES plant (id) ON DELETE CASCADE,
    task TEXT CHECK (task IS NULL OR task IN ('water', 'fertilise', 'root_check', 'rotate', 'mist')),
    kind TEXT NOT NULL
        CHECK (kind IN ('check', 'done', 'snooze', 'skip', 'change', 'note', 'withdraw')),
    occurred_at INTEGER NOT NULL,
    tz TEXT NOT NULL CHECK (length(tz) > 0),
    person_id BLOB NOT NULL REFERENCES person (id),
    session_id BLOB CHECK (session_id IS NULL OR length(session_id) = 16),
    supersedes_id BLOB REFERENCES event (id) ON DELETE CASCADE,
    payload TEXT NOT NULL CHECK (json_valid(payload)),
    CHECK (CASE WHEN kind IN ('change', 'note') THEN task IS NULL
                WHEN kind = 'withdraw' THEN 1
                ELSE task IS NOT NULL END),
    CHECK ((kind = 'withdraw') = (supersedes_id IS NOT NULL))
) WITHOUT ROWID;

CREATE INDEX event_plant ON event (plant_id, id);
CREATE INDEX event_supersedes ON event (supersedes_id) WHERE supersedes_id IS NOT NULL;

-- The log is append-only: an event is never changed, only withdrawn by a later one.
CREATE TRIGGER event_never_changes BEFORE UPDATE ON event
BEGIN
    SELECT RAISE (ABORT, 'events are never changed');
END;

CREATE TABLE photo (
    id BLOB PRIMARY KEY CHECK (length(id) = 16),
    plant_id BLOB NOT NULL REFERENCES plant (id) ON DELETE CASCADE,
    taken_at INTEGER NOT NULL,
    tz TEXT NOT NULL CHECK (length(tz) > 0),
    image BLOB NOT NULL,
    thumb BLOB NOT NULL,
    width INTEGER NOT NULL CHECK (width BETWEEN 1 AND 2048),
    height INTEGER NOT NULL CHECK (height BETWEEN 1 AND 2048),
    caption TEXT,
    created_by BLOB NOT NULL REFERENCES person (id),
    hlc INTEGER NOT NULL
) WITHOUT ROWID;

CREATE INDEX photo_plant ON photo (plant_id, taken_at);

CREATE TABLE setting (
    key TEXT PRIMARY KEY
        CHECK (key IN ('hemisphere', 'reminders', 'reminder_time', 'reminder_requests', 'reminded_on', 'first_run')),
    value TEXT NOT NULL,
    hlc INTEGER NOT NULL
) WITHOUT ROWID;

-- A cache, rebuilt from the plan and its events; never the source of truth.
CREATE TABLE schedule (
    plan_id BLOB PRIMARY KEY REFERENCES care_plan (id) ON DELETE CASCADE,
    next_check_on TEXT NOT NULL,
    window_from TEXT NOT NULL,
    window_to TEXT NOT NULL,
    rhythm_days REAL NOT NULL CHECK (rhythm_days > 0),
    confidence TEXT NOT NULL CHECK (confidence IN ('first_guess', 'learning', 'learned', 'pinned')),
    reason TEXT NOT NULL CHECK (json_valid(reason)),
    algorithm INTEGER NOT NULL CHECK (algorithm >= 1),
    computed_at INTEGER NOT NULL
) WITHOUT ROWID;
