# fictory

[![CI](https://github.com/Bindles/fictory/actions/workflows/ci.yml/badge.svg)](https://github.com/Bindles/fictory/actions/workflows/ci.yml)

Test data factories, TOML fixtures and fake values for Rust.

Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Fictory is a workspace of small crates. The core builds typed factories and
sequence values. Fixtures, fake values and database adapters are separate
crates, so a test only pays for what it uses.

- Typed factory builders with per-field overrides.
- Named sequences for stable unique values.
- Foreign-key associations that create the parent record.
- TOML fixtures with named rows and references, in `fictory-fixtures`.
- English fake values, in `fictory-fake`.
- `Store` adapters for Iron, SQLx and Diesel.
- Deterministic seeds and sequences per thread.

The core has no web framework, no database driver, no TOML parser and no fake
data.

## Crates

| Crate | Role |
| --- | --- |
| `fictory` | Factories, sequences and the `Store` trait |
| `fictory-derive` | `#[derive(fictory::Factory)]` |
| `fictory-fixtures` | TOML fixtures with named rows and references |
| `fictory-fake` | English fake values from `fake` 5.1 |
| `fictory-iron` | The `Store` adapter for Iron's ORM |
| `fictory-sqlx` | The `Store` adapter for SQLx |
| `fictory-diesel` | The `Store` adapter for Diesel |

`fictory-fixtures` and `fictory-fake` are separate crates. Neither depends on
the other.

## Install

The crates are not on crates.io yet. Use the git repository:

```toml
[dependencies]
fictory = { git = "https://github.com/Bindles/fictory" }
```

The `fictory` crate enables the derive feature by default.

For fixtures, add the fixtures crate and `serde` for the model:

```toml
fictory-fixtures = { git = "https://github.com/Bindles/fictory" }
serde = { version = "1", features = ["derive"] }
```

For fake values:

```toml
fictory-fake = { git = "https://github.com/Bindles/fictory" }
```

For a database adapter:

```toml
fictory-sqlx = { git = "https://github.com/Bindles/fictory" }
```

The adapters are not published. The Iron adapter uses Iron from git.

> **When the crates are published.** On crates.io the same dependencies take a
> version: `fictory = "0.1.0"`, `fictory-fixtures = "0.1.0"`,
> `fictory-fake = "0.1.0"` and `fictory-derive = "0.1.0"` instead of
> `git = "..."`. The exact lines to change are in the
> [release checklist](https://github.com/Bindles/bindles/blob/main/RELEASE.md).

## Factories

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

### Field options

- `#[factory(sequence = "name")]`: a named counter, as a `String`. Add
  `format = "...{}..."` to shape the value.
- `#[factory(default = expr)]`: a Rust expression.
- `#[factory(with = path)]`: call `path(ctx)`. A closure also works.
- `#[factory(assoc = Type)]`: build and save a `Type` for a nested field.
- `#[factory(belongs_to = Type)]`: build and save a parent and use its key for
  a foreign-key field.
- `#[factory(primary_key)]`: marks the field that `belongs_to` reads and that
  fixtures use for references. Give the field a default, usually `0`; the
  store sets the real value on insert.
- No attribute: the value is required. `build` returns `MissingField`.

## Fixtures

`fictory-fixtures` is a separate crate. It depends on `fictory` and does not
depend on `fictory-fake`.

Rows with no references use an array of tables:

```toml
[[users]]
email = "ada@example.com"
active = true
```

```rust
use fictory_fixtures::Fixtures;

let fixtures = Fixtures::from_toml_str(input)?;
fixtures.seed::<User>(&mut store)?;
```

Name a row when another row points to it:

```toml
[teams.core]
id = 0
name = "Core"

[members.ada]
id = 0
email = "ada@example.com"
team_id = { ref = "teams.core" }
```

```rust
let count = fixtures.seed_all::<(Team, Member)>(&mut store)?;
```

`seed_all` saves the parent before the child and replaces the reference with
the parent's key. `Team` and `Member` derive `serde::Deserialize` and
`fictory::Factory`, and each key field has `#[factory(primary_key)]`. A row
has every field of the model. The `id = 0` lines are placeholders, because the
store sets the key.

`seed_all` saves a parent before its child, even when the file lists the
child first. Outside that dependency, named rows are visited in name order
and array rows in file order. A table in the file with no type in the tuple
is an error. Tuples of one to twelve model types are supported.

`records` and `seed` do not resolve references. A row with a reference returns
an error; use `seed_all`.

`fictory-fixtures` has its own `Error` type. A store error is wrapped in
`Error::Store`. `seed_all` decodes each row just before it saves it, so a
decode or store error can leave earlier rows saved. Use a transaction in the
store when seeding must be all-or-nothing.

See [`crates/fictory-fixtures/README.md`](crates/fictory-fixtures/README.md)
for the full fixture guide.

## Fake values

`fictory-fake` is a separate crate. It depends on `fictory` and does not
depend on `fictory-fixtures`.

```rust
#[derive(Debug, Clone, fictory::Factory)]
#[factory(table = "users")]
struct User {
    #[factory(with = fictory_fake::name)]
    name: String,
    #[factory(with = fictory_fake::sequenced_email)]
    email: String,
}
```

Values use the `fictory` context seed, so the same seed gives the same values.
`sequenced_email` and `sequenced_username` are unique on one thread between
resets, not across threads. Add a database unique index for a hard guarantee.

## Stores and adapters

Implement `fictory::Store` for your data layer. The derive implements
`fictory::Model` for you.

| Store | Crate | Notes |
| --- | --- | --- |
| `MemoryStore` | `fictory` | For tests and examples. It does not set ids. |
| `IronStore` | `fictory-iron` | Iron database, blocked on a private Tokio runtime |
| `SqlxStore` | `fictory-sqlx` | SQLx pool and runtime, generic over the database |
| `DieselStore` | `fictory-diesel` | Diesel connection, generic over the backend |

The Iron, SQLx and Diesel tests use SQLite. The SQLx and Diesel model traits
are generic over the backend, but only SQLite is tested in this repository.

See the crate README for each adapter. The SQLx and Diesel stores are not
transaction-aware; use a custom store for all-or-nothing seeding.

## Determinism

The seed and the sequences live in the current thread.

```rust
fictory::set_seed(7); // resets the seed and the sequences
fictory::reset();     // returns to the default seed
```

The same seed makes the same fake values. A fixed seed is the default, so a
failed test runs with the same data again. The Rust test harness gives each
test its own thread, so tests do not share sequences.

## Design

- The core is small: factories, sequences and the `Store` trait.
- Fixtures are opt-in in `fictory-fixtures`.
- Fake values are opt-in in `fictory-fake`.
- Database adapters are opt-in and live outside the core.
- The core has no TOML parser, no fake data and no database driver.

This keeps a factory-only test free of fixture and faker dependencies.

## Development

The workspace uses Rust 1.89 for the adapters and Rust 1.85 for the core,
fixtures and faker crates.

```text
cargo +1.89.0 fmt --all --check
cargo +1.89.0 clippy --workspace --all-targets --locked -- -D warnings
cargo +1.89.0 test --workspace --locked
cargo +1.85.0 test -p fictory -p fictory-fixtures -p fictory-fake --locked
```

The CI workflow runs the same commands on pushes to `main` and on pull
requests.

## Documentation

- [Website](website/index.html)
- [Guide](website/docs.html)
- [Blog: Introducing fictory](website/blog/announcing-fictory.html)
- Crate READMEs: [`fictory`](crates/fictory/README.md),
  [`fictory-fixtures`](crates/fictory-fixtures/README.md),
  [`fictory-fake`](crates/fictory-fake/README.md),
  [`fictory-iron`](crates/fictory-iron/README.md),
  [`fictory-sqlx`](crates/fictory-sqlx/README.md),
  [`fictory-diesel`](crates/fictory-diesel/README.md)

## Publishing

Publish the core crates in this order:

1. `cargo publish -p fictory-derive`
2. `cargo publish -p fictory`
3. `cargo publish -p fictory-fixtures`
4. `cargo publish -p fictory-fake`

The adapters are not published yet.

## Status

Version 0.1. The core, fixtures, faker and the Iron, SQLx and Diesel adapters
work.

## License

MIT
