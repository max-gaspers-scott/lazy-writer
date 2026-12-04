use std::process::Output;

use regex::Regex;

fn main() {
    // Test your library functions here
    let msg = "type text for use vim for long edits".to_string();
    let patter_output = lazy_writer::user_input(&msg);
    println!("{patter_output}");

    let patter_output = lazy_writer::pattern_input(&msg, Regex::new(r"\d+").unwrap());
    println!("{patter_output}");
}
