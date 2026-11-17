use std::env;
use reqwest::blocking::Client;
use serde::Deserialize;
#[derive(Debug, Deserialize)]
mod tba {
    const ENDPOINT: &str = "https://www.thebluealliance.com/api/v3";
    const API_KEY: &str = env::var("TBA_API_KEY");

    pub struct Event {
        pub key: &str,
        pub year: &u32,
        pub name: &str,
        pub event_type: &u32,
        pub week: &u32,
    };

    pub fn get_event(event_key : &str) {
        let url = format!("{}/event/{}", ENDPOINT, event_key);
        let client = Client::new();

        let event = client
            .get(&url)
            .header("X-TBA-Auth-Key", API_KEY)
            .send()?
            .error_for_status()?
            .json();

        Ok(event)
    };

}