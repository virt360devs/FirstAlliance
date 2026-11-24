#![allow(dead_code)]
#![allow(unused_imports)]
mod tba;
mod db;
use std::env;
use tba::{api_get_event, api_get_match, Event, Match, Alliance, AllianceColor};
use db::{create_connection, db_set_event, db_get_event};
use rusqlite::{Connection, Result, params};

fn main() {
    println!("Hello, world!");
    let key: String = env::var("TBA_API_KEY").expect("Set the TBA_API_KEY environment variable");
    let main_conn: Connection = create_connection().unwrap();

    let api_event_a: Event = api_get_event("2026misal", &key).unwrap();
    let _ = db_set_event(&api_event_a, &main_conn);
    let db_event_b: Event = db_get_event("2026misal", &main_conn).unwrap();
    println!("{}", db_event_b.week.unwrap().to_string())
}