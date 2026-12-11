# fictory-iron

The `fictory::Store` adapter for [Iron](https://github.com/Bindles/iron).

```rust
use fictory_iron::IronStore;
use iron::orm::Database;

let mut store = IronStore::new(Database::memory())?;
store.register::<Post>();

let post = PostFactory::new().create(&mut store)?;
```

Register every model that fictory inserts. The Iron table name must equal the
fictory table name.

The model derives `serde::Serialize`, `serde::Deserialize` and `iron::Model`.
Iron's derive names `serde_json` in its generated code, so a crate that
derives the model needs `serde_json` as a dependency.

Iron's database is async and fictory's store is sync. The adapter blocks the
current thread on a private Tokio runtime, so call it from a normal thread,
not from inside an async runtime.

The adapter needs Rust 1.89, because Iron does. The other fictory crates need
Rust 1.85. The Iron dependency is a git revision, and the Iron version used
here is not published yet, so this crate is not published.

## License

MIT
