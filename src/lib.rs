use edit::edit;
use inquire::{
    Editor, Text,
    error::InquireResult,
    ui::{Color, RenderConfig, Styled},
};
/// A simple programe that handels getting userinput and error haneling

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

    if usr_msg == "vim" {
        match inquire::Editor::new("type your message").prompt() {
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
