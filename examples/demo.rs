fn main() {
    // Test your library functions here
    let msg = "vim".to_string();
    let output = cool_cli_input::get_input(&msg);
    print!("{output}");
}
