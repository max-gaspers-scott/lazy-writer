//! A simple programe that handels getting userinput and error haneling

pub fn get_input(msg: &str) -> String {
    println!("{msg}");
    let mut input = String::new();
    match std::io::stdin().read_line(&mut input) {
        Ok(_) => input.trim(),
        Err(e) => {
            println!("error getting input: {e}");
            get_input(msg)
        }
    }
}
