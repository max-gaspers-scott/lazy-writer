# CLI Input

Very simple way to get text input from user, retries on error

it allows the user to enter there message with an editor like vim if the type "vim" as their message. 

```rust
use user_input::get_input;

main(){
    let input = get_input("what is your message");

    println!("{}", input);
}
```

see examples.rs for more examples
