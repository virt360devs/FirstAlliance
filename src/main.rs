mod tba;
use std::env;
use tba::get_event;
fn main() {
    println!("Hello, world!");
    let key: String = env::var("TBA_API_KEY").expect("Set the TBA_API_KEY environment variable");

    let test = get_event("2026misal", &key).unwrap().name;
    println!("{}", &test);
}