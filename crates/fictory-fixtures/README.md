# fictory-fixtures

TOML fixtures for [`fictory`](https://github.com/Bindles/fictory) test
factories.

This crate is separate from `fictory-fake`. It depends on the core `fictory`
crate and does not depend on the faker crate.

The crates are not on crates.io yet. Use the git repository:

```toml
[dependencies]
fictory = { git = "https://github.com/Bindles/fictory" }
fictory-fixtures = { git = "https://github.com/Bindles/fictory" }
serde = { version = "1", features = ["derive"] }
```

> **When the crate is published.** On crates.io the same dependency takes a
> version: `fictory-fixtures = "0.1.0"` instead of `git = "..."`. The exact
> lines to change are in the
> [release checklist](https://github.com/Bindles/bindles/blob/main/RELEASE.md).

## Rows without references

An array of tables keeps file order:

```toml
[[users]]
email = "ada@example.com"
active = true
```

```rust
use fictory_fixtures::Fixtures;

#[derive(Debug, Clone, serde::Deserialize, fictory::Factory)]
#[factory(table = "users")]
struct User {
    email: String,
    active: bool,
}

let fixtures = Fixtures::from_toml_str(input)?;
let users: Vec<User> = fixtures.records::<User>("users")?;
let count = fixtures.seed::<User>(&mut store)?;
```

## Named rows and references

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

`seed_all` saves the parent first and replaces the reference with the parent's
key:

```rust
let count = fixtures.seed_all::<(Team, Member)>(&mut store)?;
```

`Team` and `Member` derive `serde::Deserialize` and `fictory::Factory`, and
each key field has `#[factory(primary_key)]`. The `id = 0` line is a
placeholder, because the store sets the key. A key field can use
`#[serde(default)]` instead.

## Model requirements

- A fixture row must deserialize into the model.
- `seed` needs a `fictory::Model`; `records` needs only a deserializable
  type.
- `seed_all` needs a primary key for each type: the `fictory::Factory` derive
  adds one for a field with `#[factory(primary_key)]`.
- The key must serialize to a TOML value. Numbers and strings work.

## Ordering

`seed_all` saves a parent before its child, even when the file lists the
child first. Outside that dependency, named rows are visited in name order
and array rows in file order. A table in the file with no type in the tuple
is an error. Tuples of one to twelve model types are supported.

`records` and `seed` do not resolve references. A row with a reference returns
`Error::FixtureRefUnresolved`; use `seed_all` for rows with references.

## Errors

The crate has its own `fictory_fixtures::Error`. It reports invalid TOML, a
bad table shape, a row that does not match the model, unknown references,
reference cycles, a missing model type, a bad row key and file errors. A store
error is wrapped in `Error::Store`.

`seed_all` decodes each row just before it saves it. A decode or store error
can leave earlier rows saved. Use a transaction in the store when seeding must
be all-or-nothing.

## MSRV

Rust 1.85, like the core crate.

## License

MIT
