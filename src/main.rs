mod tba;
mod db;
use std::env;
use tba::{get_event, get_match};
fn main() {
    println!("Hello, world!");
    let key: String = env::var("TBA_API_KEY").expect("Set the TBA_API_KEY environment variable");

    let test = &get_match("2026misal_qm1", &key).unwrap().red.teams[1];
    println!("{}", &test);
}