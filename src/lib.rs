//! `lazy_writer` lets you switch between quick text input and vim style editing
//! even mid typing
//! add 'vim' to the end of you input and hit enter to switch to vim mode
//! ```rust,ignore
//! let msg = "add text or use vim for long edits edit".to_string();
//! let output = lazy_writer::get_input(&msg);
//! print!("you typed: "{output}");

use edit::edit;

use regex::Regex;

pub fn pattern_input(msg: &str, regx: Regex) -> String {
    println!("{msg}");
    let mut user_msg = String::new();
    loop {
        match std::io::stdin().read_line(&mut user_msg) {
            Ok(_) => {
                user_msg = user_msg.trim().to_string();
                break;
            }
            Err(e) => {
                println!("error: {e}. will try again");
            }
        };
    }

    if user_msg.ends_with("vim") {
        let mut new_str = user_msg.clone();
        // get rid of the vim letters
        // TODO: note to self, your better than this :(
        new_str.pop();
        new_str.pop();
        new_str.pop();
        loop {
            match edit(&new_str) {
                Ok(t) => {
                    user_msg = t;
                    break;
                }
                Err(e) => {
                    println!("error: {}, try again", e);
                }
            }
        }
    }

    if !regx.is_match(&user_msg.to_string()) {
        println!("that does not match the correct pattern");
        user_msg = pattern_input(msg, regx.clone());
    }

    user_msg
}

pub fn user_input(msg: &str) -> String {
    println!("{msg}");
    let mut user_msg = String::new();
    loop {
        match std::io::stdin().read_line(&mut user_msg) {
            Ok(_) => {
                user_msg = user_msg.trim().to_string();
                break;
            }
            Err(e) => {
                println!("error: {e}. will try again");
            }
        };
    }

    if user_msg.ends_with("vim") {
        let mut new_str = user_msg.clone();
        // get rid of the vim letters
        // TODO: note to self, your better than this :(
        new_str.pop();
        new_str.pop();
        new_str.pop();
        loop {
            match edit(&new_str) {
                Ok(t) => {
                    user_msg = t;
                    break;
                }
                Err(e) => {
                    println!("error: {}, try again", e);
                }
            }
        }
    }

    user_msg
}
