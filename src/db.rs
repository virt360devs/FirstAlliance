#![allow(dead_code)]
#![allow(unused_imports)]
use rusqlite::{Connection, Result, params};
use rusqlite::types::{ToSql, ToSqlOutput, FromSql, FromSqlError, FromSqlResult, ValueRef};
use crate::tba::{Match, Event, AllianceColor, Alliance, Match_Team};

impl FromSql for AllianceColor {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "red" => Ok(AllianceColor::Red),
            "blue" => Ok(AllianceColor::Blue),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

pub fn create_connection() -> Result<Connection, rusqlite::Error> {
    Connection::open("./db/firstAlliance.db")
}


impl ToSql for AllianceColor {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        let s = match self {
            AllianceColor::Red => "red",
            AllianceColor::Blue => "blue",
        };
        Ok(ToSqlOutput::from(s))
    }
}


pub fn db_set_alliance(match_key : &str, alliance : &Alliance, conn : &Connection) -> Result<()> {
  conn.execute(
    "INSERT INTO match_alliances (key, match_key, alliance_color, score, auto_score, tele_score, clean_score)
    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
    ON CONFLICT(KEY) DO UPDATE SET
        match_key = excluded.match_key,
        alliance_color = excluded.alliance_color,
        score = excluded.score,
        auto_score = excluded.auto_score,
        tele_score = excluded.tele_score,
        clean_score = excluded.clean_score",
        params![alliance.key, match_key, alliance.alliance, alliance.score, alliance.auto_score, alliance.tele_score, alliance.clean_score]
  )?;
  for team in &alliance.teams {
    db_set_match_team(match_key, &alliance.key, team, conn)?;
  }
  Ok(())
}

pub fn db_set_match_team(match_key : &str, alliance_key : &str, team : &Match_Team, conn : &Connection) -> Result<()> {
    conn.execute(
        "INSERT INTO match_team (match_key, alliance_key, team_key, epa_after)
        VALUES (?1, ?2, ?3, ?4)
        ON CONFLICT(match_key, team_key) DO UPDATE SET
            alliance_key = excluded.alliance_key,
            epa_after = excluded.epa_after",
            params![match_key, alliance_key, team.key, team.epa_after]
    )?;
    Ok(())
}

pub fn db_set_match(m: &Match, conn : &Connection) -> Result<()> {
    conn.execute(
        "INSERT INTO matches (key, event_key, time, red_score, blue_score)
        VALUES (?1, ?2, ?3, ?4, ?5)
        ON CONFLICT(KEY) DO UPDATE SET
            event_key = excluded.event_key,
            time = excluded.time,
            red_score = excluded.red_score,
            blue_score = excluded.blue_score",
            params![m.key, m.event_key, m.time, m.red_score, m.blue_score]
    )?;
    db_set_alliance(&m.key, &m.red, conn)?;
    db_set_alliance(&m.key, &m.blue, conn)?;
    Ok(())
}

pub fn db_set_event(event : &Event, conn : &Connection) -> Result<()> {
    conn.execute(
        "INSERT INTO events (key, year, name, event_type, week)
        VALUES (?1, ?2, ?3, ?4, ?5)
        ON CONFLICT(KEY) DO UPDATE SET
            year = excluded.year,
            name = excluded.name,
            event_type = excluded.event_type,
            week = excluded.week",
            params![event.key, event.year, event.name, event.event_type, event.week]
    )?;
    Ok(())
}

pub fn db_get_alliance(alliance_key : &str, conn: &Connection) -> Result<Alliance> {
    let mut stmt = conn.prepare("SELECT team_key, epa_after FROM match_team WHERE alliance_key = ?1")?;
    let teams = stmt
        .query_map(params![alliance_key], |row| {
            Ok(Match_Team {
                key: row.get(0)?,
                epa_after: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<Match_Team>>>()?;

    conn.query_row(
        "SELECT key, alliance_color, score, auto_score, tele_score, clean_score FROM match_alliances WHERE key = ?1",
        params![alliance_key],
        |row| {
            Ok(Alliance {
                key: row.get(0)?,
                alliance: row.get(1)?,
                teams: teams,
                score: row.get(2)?,
                auto_score: row.get(3)?,
                tele_score: row.get(4)?,
                clean_score: row.get(5)?,
            })
        },

    )
}

pub fn db_get_match_team(match_key : &str, team_key : &str, conn : &Connection) -> Result<Match_Team> {
    conn.query_row(
        "SELECT team_key, epa_after FROM match_team WHERE match_key = ?1 AND team_key = ?2",
        params![match_key, team_key],
        |row| {
            Ok(Match_Team {
                key: row.get(0)?,
                epa_after: row.get(1)?,
            })
        },

    )
}

pub fn db_get_match(match_key : &str, conn : &Connection) -> Result<Match> {
    let red = db_get_alliance(&format!("{}_{:?}", match_key, AllianceColor::Red), conn)?;
    let blue = db_get_alliance(&format!("{}_{:?}", match_key, AllianceColor::Blue), conn)?;

    conn.query_row(
        "SELECT key, event_key, time, red_score, blue_score FROM matches WHERE key = ?1",
        params![match_key],
        |row| {
            Ok(Match {
                key: row.get(0)?,
                event_key: row.get(1)?,
                time: row.get(2)?,
                red_score: row.get(3)?,
                blue_score: row.get(4)?,
                red: red,
                blue: blue,
            })
        },

    )
}


pub fn db_get_event(event_key : &str, conn : &Connection) -> Result<Event> {
    conn.query_row(
        "SELECT key, year, name, event_type, week FROM events WHERE key = ?1",
        params![event_key],
        |row| {
            Ok(Event {
                key: row.get(0)?,
                year: row.get(1)?,
                name: row.get(2)?,
                event_type: row.get(3)?,
                week: row.get(4)?,
            })
        },

    )
}