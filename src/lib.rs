//! `cool_cli_input` lets you switch between quick text input and vim style editing
//! even mid typing
//! add 'vim' to the end of you input and hit enter to switch to vim mode
//! ```rust,ignore
//! let msg = "add text or use vim for long edits edit".to_string();
//! let output = cool_cli_input::get_input(&msg);
//! print!("you typed: "{output}");

use edit::edit;

pub fn get_input(msg: &str) -> String {
    println!("{msg}");
    let mut input = String::new();
    let usr_msg = match std::io::stdin().read_line(&mut input) {
        Ok(_) => input.trim().to_string(),
        Err(e) => {
            println!("error getting input: {e}");
            get_input(msg)
        }
    };

    if usr_msg.ends_with("vim") {
        let mut new_str = usr_msg.clone();
        // get rid of the vim letters
        new_str.pop();
        new_str.pop();
        new_str.pop();
        match edit(new_str) {
            Ok(t) => t,
            Err(e) => {
                println!("error: {}, try again", e);
                get_input(msg)
            }
        }
    } else {
        usr_msg
    }
}
