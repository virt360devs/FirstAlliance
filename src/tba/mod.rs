

pub mod tba {
    use std::env;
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
    
    pub fn get_event(event_key : &str) -> Result<Event, reqwest::Error> {
        let url = format!("{}/event/{}", ENDPOINT, event_key);
        let client = Client::new();

        let event = client
            .get(&url)
            .header("X-TBA-Auth-Key", env::var("TBA_API_KEY").expect("Set the TBA_API_KEY environment variable"))
            .send()?
            .error_for_status()?
            .json()?;

        return Ok(event);
    }

}