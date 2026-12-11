# fictory

Typed test data factories for Rust.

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

The core has factories, sequences and the `Store` trait. It has no database
driver, no TOML parser and no fake data. Seeds and sequences are per thread.

## Related crates

- `fictory-derive`: the derive macro, enabled by this crate's `derive` feature.
- `fictory-fixtures`: TOML fixtures with named rows and references.
- `fictory-fake`: fake values from `fake` 5.1.
- `fictory-iron`, `fictory-sqlx`, `fictory-diesel`: `Store` adapters.

Fixtures and fake values are separate crates. They do not depend on each
other.

## License

MIT
