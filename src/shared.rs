#![allow(dead_code)]
use rusqlite::Connection;
use rusqlite::types::{Assign, FromSql, FromSqlError, FromSqlResult, ToSql, ValueRef};
use serde::Deserialize;
use jiff::{civil, tz, Timestamp};
//put structs in here, for organization.
pub struct Reader {
    pub api_key: String,
    pub db_connection: Connection,
}

#[derive(Debug, Deserialize)]
pub struct Event {
    pub key: String,
    pub year: u32,
    pub name: String,
    pub event_type: i32,
    pub week: Option<u32>,
    pub start_date: String, 
    pub end_date: String,   
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum AllianceColor {
    Red,
    Blue,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum EventStatus {
    Upcoming,
    Ongoing,
    Completed,
}

pub struct Match_Team {
    pub key: String,
    pub epa_after: f64,
}

pub struct Alliance {
    pub key: String,
    pub alliance: AllianceColor,
    pub teams: Vec<Match_Team>,
    pub score: i64,
    pub auto_score: i64,
    pub tele_score: i64,
    pub clean_score: i64,
}

pub struct Match {
    pub key: String,
    pub event_key: String,
    pub time: i64,
    pub red_score: i64,
    pub blue_score: i64,
    pub red: Alliance,
    pub blue: Alliance,
}

pub fn check_event_status(event : &Event) -> Result<EventStatus, jiff::Error> {
    fn is_after_date(date : &str) -> Result<bool, jiff::Error> {
        let date_formatted : civil::Date = date.parse()?;
        let ts = date_formatted.to_zoned_datetime(tz::TimeZone::UTC)?.timestamp().as_second();
        let now : i64 = Timestamp::now().as_second();
        Ok(now > ts)
    }
    if is_after_date(&event.start_date)? == true {
        if is_after_date(&event.end_date)? == true {
            return Ok(EventStatus::Completed)
        } else {
            return Ok(EventStatus::Ongoing)
        }
    } else {
        return Ok(EventStatus::Ongoing)
    }
}

impl FromSql for AllianceColor {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "red" => Ok(AllianceColor::Red),
            "blue" => Ok(AllianceColor::Blue),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

impl ToSql for AllianceColor {
    fn to_sql(&self, a: Assign) -> rusqlite::Result<()> {
        let s = match self {
            AllianceColor::Red => "red",
            AllianceColor::Blue => "blue",
        };
        s.to_sql(a)
    }
}
