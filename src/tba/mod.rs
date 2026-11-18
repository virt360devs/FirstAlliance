use reqwest::blocking::Client;
use serde::Deserialize;
const ENDPOINT: &str = "https://www.thebluealliance.com/api/v3";
#[derive(Debug, Deserialize)]
pub struct Event {
    pub key: String,
    pub year: u32,
    pub name: String,
    pub event_type: i32,
    pub week: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct Match {
    pub key: String,
    pub event_key: String,
    pub time: u32,
    pub red_score: u32,
    pub blue_score: u32,
}

pub fn get_event(event_key : &str, key : &String) -> Result<Event, reqwest::Error> {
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
