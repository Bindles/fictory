# fictory

Test data factories and fixtures for Rust.

`fictory` brings the useful parts of Rails `factory_bot` and fixtures to Rust:

- Typed factories with per-field overrides.
- Named sequences for unique values, such as email.
- Foreign-key associations that create the parent record.
- TOML fixtures for stable records.
- A small `Store` trait, so the core works with Iron, SQLx, Diesel or a plain
  `Vec`.
- Optional fake values from the `fake` crate, with a fixed seed.

The core has no web framework and no database driver.

## Crates

| Crate | Role |
| --- | --- |
| `fictory` | Factories, sequences, fixtures and the `Store` trait |
| `fictory-derive` | `#[derive(fictory::Factory)]` |
| `fictory-fake` | English fake values from `fake` 5.1 |
| `fictory-iron` | The `Store` adapter for Iron's ORM |

The names are checked on crates.io. They are not published yet.

## Example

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
let user = UserFactory::new()
    .email("ada@example.com")
    .create(&mut store)
    .unwrap();

assert_eq!(user.email, "ada@example.com");
assert_eq!(store.count("users"), 1);
```

A model must be `Clone` and `'static`, because a store saves clones.

## Field options

- `#[factory(sequence = "name")]`: a named counter, as a `String`. Add
  `format = "...{}..."` to shape the value.
- `#[factory(default = expr)]`: a Rust expression.
- `#[factory(with = path)]`: call `path(ctx)`. A closure also works.
- `#[factory(assoc = Type)]`: build and save a `Type` for a nested field.
- `#[factory(belongs_to = Type)]`: build and save a parent and use its key for
  a foreign-key field.
- `#[factory(primary_key)]`: marks the field that `belongs_to` reads. Give the
  field a default, usually `0`; the store sets the real value on insert.
- No attribute: the value is required. `build` returns `MissingField`.

## Determinism

The seed and the sequences live in the current thread.

```rust
fictory::set_seed(7); // resets the seed and the sequences
fictory::reset();     // returns to the default seed
```

The same seed makes the same fake values. A fixed seed is the default, so a
failed test runs with the same data again. The Rust test harness gives each
test its own thread, so tests do not share sequences.

## Stores

Implement `fictory::Store` for your data layer. The derive implements
`fictory::Model` for you; the manual impl below shows the shape.

```rust
use fictory::{Record, Store};

#[derive(Debug, Clone)]
struct User {
    id: u64,
    email: String,
}

impl fictory::Model for User {
    const TABLE: &'static str = "users";
}

struct Db {
    users: Vec<User>,
    next_id: u64,
}

impl Store for Db {
    fn insert(&mut self, table: &'static str, record: &mut dyn Record) -> fictory::Result<()> {
        match table {
            "users" => {
                let user = record
                    .as_any_mut()
                    .downcast_mut::<User>()
                    .expect("users row");
                self.next_id += 1;
                user.id = self.next_id;
                self.users.push(user.clone());
                Ok(())
            }
            other => Err(fictory::Error::Store {
                table: other,
                message: "unknown table".to_owned(),
            }),
        }
    }
}
```

`MemoryStore` is included for tests and examples. It does not set ids.

## Iron

`fictory-iron` saves records with Iron's ORM:

```rust
use fictory_iron::IronStore;
use iron::orm::Database;

let mut store = IronStore::new(Database::memory()).unwrap();
store.register::<Post>();
let post = PostFactory::new().create(&mut store).unwrap();
```

Register each model. Its Iron table name must equal its fictory table name.
Iron's database is async and fictory's store is sync, so the adapter blocks
the current thread on a private Tokio runtime. Call it from a normal thread,
not from inside an async runtime.

The adapter needs Rust 1.89, because Iron does. The other crates stay at 1.85.
The Iron dependency is a git revision, and the Iron version used here is not
published yet, so `fictory-iron` is not published.

## Fixtures

```toml
[[users]]
name = "Ada"
email = "ada@example.com"
```

```rust
let fixtures = fictory::Fixtures::from_toml_str(input).unwrap();
fixtures.seed::<User>(&mut store).unwrap();
```

Fixtures are static, so a change to `fake` cannot change them. Version 0.1
fixtures are flat rows: they do not reference other rows yet. `seed` decodes
every row before the first insert. A store error can still leave earlier rows
saved, so use a transaction in the store when seeding must be all-or-nothing.

## Publishing

Publish in this order:

1. `cargo publish -p fictory-derive`
2. `cargo publish -p fictory`
3. `cargo publish -p fictory-fake`

## Status

Version 0.1. The core, faker and Iron adapter work.

## License

MIT
