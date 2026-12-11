CREATE TABLE events (
    key TEXT PRIMARY KEY,
    year INTEGER NOT NULL,
    name TEXT NOT NULL,
    event_type INTEGER NOT NULL,
    etag TEXT,
    last_modified INTEGER,
    computed_at INTEGER,
    week INTEGER,
    start_date TEXT NOT NULL,
    end_date TEXT NOT NULL
);

CREATE TABLE matches (
    key TEXT PRIMARY KEY,
    event_key TEXT NOT NULL REFERENCES events(key),
    time INTEGER nullable,
    red_score INTEGER,
    blue_score INTEGER
);
CREATE TABLE match_alliances (
    key TEXT PRIMARY KEY,
    match_key TEXT NOT NULL REFERENCES matches(key),
    alliance_color TEXT NOT NULL CHECK (alliance_color in ('red', 'blue')),
    score INTEGER,
    auto_score INTEGER,
    tele_score INTEGER,
    clean_score INTEGER
);
CREATE TABLE match_team (
    match_key TEXT NOT NULL REFERENCES matches(key),
    alliance_key TEXT NOT NULL REFERENCES match_alliances(key),
    team_key TEXT NOT NULL,
    epa_after REAL,
    PRIMARY KEY (match_key, team_key)
);
CREATE INDEX idx_match_key ON match_alliances(match_key);
CREATE INDEX idx_team_key ON match_team(team_key);
CREATE INDEX idx_event_key ON matches(event_key);
CREATE INDEX idx_time ON matches(time);
CREATE INDEX idx_year ON events(year);