# fictory-diesel

The `fictory::Store` adapter for [Diesel](https://diesel.rs).

Diesel is sync, so the store owns the connection and saves each record on it.
Each model implements `DieselModel<C>`:

```rust
use fictory_diesel::DieselModel;
use diesel::sqlite::SqliteConnection;

impl DieselModel<SqliteConnection> for Post {
    fn insert(&mut self, connection: &mut SqliteConnection)
        -> Result<(), diesel::result::Error>
    {
        let id = diesel::insert_into(posts::table)
            .values(&NewPost {
                title: &self.title,
                published: self.published,
            })
            .returning(posts::id)
            .get_result(connection)?;
        self.id = id;
        Ok(())
    }
}
```

Then register the model and create records:

```rust
use fictory_diesel::DieselStore;

let mut store = DieselStore::new(connection);
store.register::<Post>();
let post = PostFactory::new().create(&mut store)?;
```

Use `store.connection()` or `store.connection_mut()` for queries after a
factory run. The model needs `#[derive(fictory::Factory)]` and a
`DieselModel` impl. The Diesel table name must match the fictory table name.

The store owns the connection and inserts one row per call, so a factory run
is not one transaction. For all-or-nothing seeding, use a custom `Store` that
borrows the connection inside a transaction.

The adapter needs Rust 1.89. The SQLite test uses bundled SQLite.

## License

MIT
