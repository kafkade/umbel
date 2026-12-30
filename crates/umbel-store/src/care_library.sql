-- The care library (specs/001-v1-daily-care/data-model.md "The care library").
-- Public data only, CC0; written by build-library, read by umbel-store.
CREATE TABLE meta (
    library_version INTEGER NOT NULL,
    built_on TEXT NOT NULL,
    licence TEXT NOT NULL CHECK (licence = 'CC0-1.0'),
    wfo_release TEXT
);
CREATE TABLE entry (
    species_id TEXT PRIMARY KEY,
    accepted_name TEXT NOT NULL,
    rank TEXT NOT NULL,
    light_group TEXT NOT NULL CHECK (light_group IN ('low', 'medium', 'high')),
    dryness_target TEXT NOT NULL CHECK (dryness_target IN ('top', 'half', 'full')),
    first_check_min INTEGER NOT NULL,
    first_check_max INTEGER NOT NULL,
    recheck_min INTEGER NOT NULL,
    recheck_max INTEGER NOT NULL,
    min_days INTEGER NOT NULL,
    max_days INTEGER NOT NULL,
    rest TEXT NOT NULL CHECK (rest IN ('none', 'winter')),
    humidity_note TEXT,
    temperature_min_c INTEGER,
    CHECK (first_check_min <= first_check_max),
    CHECK (recheck_min <= recheck_max),
    CHECK (min_days <= max_days)
) WITHOUT ROWID;
CREATE TABLE name (
    species_id TEXT NOT NULL REFERENCES entry (species_id),
    name TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('accepted', 'synonym', 'common', 'trade')),
    lang TEXT
);
CREATE INDEX name_lower ON name (lower(name));
CREATE TABLE toxicity (
    species_id TEXT NOT NULL REFERENCES entry (species_id),
    animal TEXT NOT NULL CHECK (animal IN ('cat', 'dog', 'human')),
    status TEXT NOT NULL CHECK (status IN ('toxic', 'non_toxic', 'unknown')),
    part TEXT,
    effects TEXT,
    serious INTEGER,
    PRIMARY KEY (species_id, animal)
) WITHOUT ROWID;
CREATE TABLE source (
    species_id TEXT NOT NULL REFERENCES entry (species_id),
    field TEXT NOT NULL,
    citation TEXT NOT NULL,
    url TEXT,
    accessed_on TEXT,
    evidence TEXT,
    reviewed_on TEXT
);