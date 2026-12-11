#![allow(dead_code)]
use rusqlite::Connection;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::Deserialize;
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
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum AllianceColor {
    Red,
    Blue,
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
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        let s = match self {
            AllianceColor::Red => "red",
            AllianceColor::Blue => "blue",
        };
        Ok(ToSqlOutput::from(s))
    }
}
