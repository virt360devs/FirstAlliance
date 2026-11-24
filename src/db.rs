#![allow(dead_code)]
#![allow(unused_imports)]
use rusqlite::{Connection, Result, params};
use crate::tba::{Match, Event, AllianceColor, Alliance};

pub fn create_connection() -> Result<Connection, rusqlite::Error> {
    Connection::open("./db/firstAlliance.db")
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