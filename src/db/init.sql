CREATE TABLE events (
    key TEXT PRIMARY KEY,
    year INTEGER NOT NULL,
    name TEXT NOT NULL,
    event_type INTEGER NOT NULL,
    etag TEXT,
    last_modified INTEGER,
    computed_at INTEGER,
    week INTEGER
);

CREATE TABLE matches (
    key TEXT PRIMARY KEY,
    event_key TEXT NOT NULL REFERENCES events(key),
    time INTEGER nullable,
    red_score INTEGER,
    blue_score INTEGER
);

CREATE TABLE match_teams (
    match_key TEXT NOT NULL REFERENCES matches(key),
    team_key TEXT NOT NULL,
    alliance TEXT NOT NULL CHECK (alliance in ('red', 'blue')),
    epa_before REAL,
    epa_after REAL,
    PRIMARY KEY (match_key, team_key)
);

CREATE INDEX idx_team_key ON match_teams(team_key);
CREATE INDEX idx_event_key ON matches(event_key);
CREATE INDEX idx_time ON matches(time);
CREATE INDEX idx_year ON events(year);