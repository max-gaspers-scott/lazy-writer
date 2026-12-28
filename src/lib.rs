//! `lazy_writer` lets you switch between quick text input and vim style editing
//! even mid typing
//! add 'vim' to the end of you input and hit enter to switch to vim mode
//! ```rust,ignore
//! let msg = "add text or use vim for long edits edit".to_string();
//! let output = lazy_writer::get_input(&msg);
//! print!("you typed: "{output}");

use edit::edit;
use regex::Regex;
use rpassword::read_password;
use std::str::FromStr;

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
        let _ = new_str.split_off(new_str.len() - 3);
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
        let _ = new_str.split_off(new_str.len() - 3);
        println!("str aver vim remove {new_str}");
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

pub fn input<T>() -> T
where
    T: FromStr,
{
    let parced_val;
    loop {
        let mut user_input = String::new();
        std::io::stdin().read_line(&mut user_input).unwrap();

        match user_input.parse::<T>() {
            Ok(v) => {
                parced_val = v;
                break;
            }
            Err(_) => {
                println!("error parcing your input");
            }
        }
    }
    parced_val
}

pub fn passwor_input(prompt: &str) -> String {
    println!("{prompt}");
    rpassword::prompt_password("Your password: ").unwrap()
}
