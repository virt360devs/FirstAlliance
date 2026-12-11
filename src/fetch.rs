#![allow(dead_code)]
#![allow(unused_imports)]
use crate::shared::{Match, Event, AllianceColor, Alliance, Match_Team, Reader};
use crate::tba::{api_get_event, api_get_alliance, api_get_match};
use crate::db::{db_set_match, db_set_event, db_get_match, db_get_event};
use rusqlite::OptionalExtension;
use std::error::Error;
// module for getting stuff (tm)

pub fn get_event(event_key : &str, read : &Reader) -> Result<Event, Box<dyn Error>> {
    if let Some(event) = db_get_event(event_key, &read.db_connection).optional()? {
        return Ok(event);
    }
    let event = api_get_event(event_key, &read.api_key)?;
    db_set_event(&event, &read.db_connection)?;
    Ok(event)
}

pub fn get_match(match_key : &str, read : &Reader) -> Result<Match, Box<dyn Error>> {
    if let Some(game) = db_get_match(match_key, &read.db_connection).optional()? {
        return Ok(game);
    }
    let game = api_get_match(match_key, &read.api_key)?;
    db_set_match(&game, &read.db_connection)?;
    Ok(game)
}
