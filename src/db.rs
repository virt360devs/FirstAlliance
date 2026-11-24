#![allow(dead_code)]
#![allow(unused_imports)]
use rusqlite::{Connection, Result, params};
use crate::tba::{Match, Event, AllianceColor, Alliance};

pub fn create_connection() -> Result<Connection, rusqlite::Error> {
    let connect: Result<Connection, rusqlite::Error> = Connection::open("./db/firstAlliance.db");
    

}

pub fn set_event(event : Event) {
    
}