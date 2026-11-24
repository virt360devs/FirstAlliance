#![allow(dead_code)]
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::Value;
const ENDPOINT: &str = "https://www.thebluealliance.com/api/v3";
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

pub struct Alliance {
    pub alliance: AllianceColor,
    pub teams: Vec<String>,
    pub score: u64,
}

pub struct Match {
    pub key: String,
    pub event_key: String,
    pub time: u64,
    pub red_score: u64, 
    pub blue_score: u64,
    pub red : Alliance,
    pub blue : Alliance,

}

pub fn api_get_event(event_key : &str, key : &String) -> Result<Event, reqwest::Error> {
    let url = format!("{}/event/{}", ENDPOINT, event_key);
    let client = Client::new();

    let event = client
        .get(&url)
        .header("X-TBA-Auth-Key", key)
        .send()?
        .error_for_status()?
        .json()?;

    return Ok(event);
}

pub fn api_get_alliance(json : &Value, color : AllianceColor) -> Alliance {
    let keys: Vec<String> = json["team_keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();

    let result = Alliance {
        alliance: color,
        teams: keys,
        score: json["score"].as_u64().unwrap() as u64
    };
    return result
}

pub fn api_get_match(match_key : &str, key : &String) -> Result<Match, reqwest::Error> {
    let url = format!("{}/match/{}", ENDPOINT, match_key);
    let client = Client::new();
    let json : Value = client
        .get(&url)
        .header("X-TBA-Auth-Key", key)
        .send()?
        .error_for_status()?
        .json()?;
    let result = Match {
        key: json["key"].as_str().unwrap().to_string(),
        event_key: json["event_key"].as_str().unwrap().to_string(),
        time: json["time"].as_u64().unwrap() as u64,
        red_score: json["alliances"]["red"]["score"].as_u64().unwrap() as u64,
        blue_score: json["alliances"]["blue"]["score"].as_u64().unwrap() as u64,
        red: api_get_alliance(&json["alliances"]["red"], AllianceColor::Red),
        blue: api_get_alliance(&json["alliances"]["blue"], AllianceColor::Blue)
    };
    return Ok(result);
}
// why isnt this working 