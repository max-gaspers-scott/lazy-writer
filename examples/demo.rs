use lazy_writer::user_input;
use regex::Regex;

use std::str::FromStr;

fn main() {
    let first = user_input("enter somthing");
    println!("{first}");
    let mut commands = lazy_writer::PresistantInput::new();
    let com = commands.get_input("command");
    println!("{com}");

    let p = lazy_writer::passwor_input("whats a password");
    println!("password is {p}");
    let msg = "type text for use vim for long edits (user input)".to_string();
    let patter_output = lazy_writer::user_input(&msg);
    println!("{patter_output}");

    let msg = "type text for use vim for long edits (pattern input)".to_string();
    let patter_output = lazy_writer::regex_input(&msg, Regex::new(r"\d+").unwrap());
    println!("{patter_output}");

    println!("enter a number:");
    let a = lazy_writer::typed_input::<i32>();
    println!("{a}");

    println!("enter a string:");
    let b = lazy_writer::typed_input::<String>();
    println!("{b}");

    #[derive(Debug)]
    struct MyStruc {
        a: i32,
        b: i32,
    }
    enum MyError {
        E,
    }

    // fn from_str(s: &str) -> Result<Self, Self::Err>;
    impl FromStr for MyStruc {
        // add code here
        fn from_str(s: &str) -> Result<Self, Self::Err> {
            let s2 = s.trim();

            let s3 = s2.parse::<i32>();
            match s3 {
                Ok(v) => Ok(MyStruc { a: v, b: 0 }),
                Err(_) => Err(MyError::E),
            }
        }
        type Err = MyError;
    }

    println!("enter a MyStruc:");
    let c = lazy_writer::typed_input::<MyStruc>();

    print!("{:?}", c);
}
