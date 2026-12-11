# fictory

Typed test data factories and TOML fixtures for Rust.

```rust
use fictory::MemoryStore;

#[derive(Debug, Clone, fictory::Factory)]
#[factory(table = "users")]
struct User {
    #[factory(sequence = "email", format = "user{}@example.com")]
    email: String,
    #[factory(default = true)]
    active: bool,
}

let mut store = MemoryStore::new();
let user = UserFactory::new().create(&mut store).unwrap();
assert_eq!(user.email, "user1@example.com");
assert_eq!(store.count("users"), 1);
```

The core is framework-agnostic. Implement `fictory::Store` for your database
or ORM. The workspace also has `fictory-derive` (the derive macro) and
`fictory-fake` (fake values from `fake` 5.1).

A model must be `Clone` and `'static`. Seeds and sequences are per thread.

## License

MIT
