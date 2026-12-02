fn main() {
    // Test your library functions here
    let msg = "type text for use vim for long edits".to_string();
    let output = cool_cli_input::get_input(&msg);
    print!("{output}");
}
