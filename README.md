# Lazy Writer
## Vim when you need it, and not when you don`t.

It allows the user to enter there input for a terminal application.
At any point the user can type "vim" and hit enter to go into vim for edits
without loosing there text


![using the crate](/lazy-write.gif)

```rust
use lazy_writer::get_input;

main(){
    let input = get_input("what is your message");

    println!("{}", input);
}
```

See examples.rs for more examples
