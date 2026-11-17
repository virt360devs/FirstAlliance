mod tba;
use tba::tba::get_event;
fn main() {
    println!("Hello, world!");
    let test = get_event("2026misal").unwrap().name;
    println!("{}", &test);
}
