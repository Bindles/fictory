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
or ORM. The workspace also has `fictory-derive` (the derive macro),
`fictory-fake` (fake values from `fake` 5.1), and adapters for Iron, SQLx and
Diesel.

A model must be `Clone` and `'static`. Seeds and sequences are per thread.

## Fixtures

```toml
[teams.core]
id = 0
name = "Core"

[members.ada]
id = 0
email = "ada@example.com"
team_id = { ref = "teams.core" }
```

Each row has every field of the model. An `id = 0` line is a placeholder
when the store sets the key.

`Fixtures::seed_all::<(Team, Member)>(&mut store)` saves a parent before its
children and fills each `{ ref = ... }` with the parent's key. Rows with no
references still use `[[table]]` arrays and `Fixtures::seed::<T>`.

## License

MIT
