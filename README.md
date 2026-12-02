# Lazy Writer
## Vim when you need it, and not when you don't.

Lazy Writer gets text input from the user in a terminal application.
At any point, the user can type `vim` and hit Enter to open Vim and keep editing,
without losing the text they've already typed.


![using the crate](/lazy-write.gif)

```rust
use lazy_writer::get_input;

fn main() {
    let input = get_input("what is your message");

    println!("{}", input);
}
```

See [`examples/demo.rs`](examples/demo.rs) for more examples.
