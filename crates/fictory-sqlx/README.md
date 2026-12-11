# fictory-sqlx

The `fictory::Store` adapter for [SQLx](https://github.com/launchbadge/sqlx).

The adapter is generic over SQLx's database. Your crate enables a database
feature, such as `sqlite`, `postgres` or `mysql`, and the adapter enables
`runtime-tokio`.

Each model implements `SqlxModel<DB>`:

```rust
use fictory_sqlx::SqlxModel;
use sqlx::{Pool, Sqlite};

impl SqlxModel<Sqlite> for Post {
    async fn insert(&mut self, pool: &Pool<Sqlite>) -> Result<(), sqlx::Error> {
        self.id = sqlx::query_scalar(
            "INSERT INTO posts (title, published) VALUES (?, ?) RETURNING id",
        )
        .bind(&self.title)
        .bind(self.published)
        .fetch_one(pool)
        .await?;
        Ok(())
    }
}
```

Create the pool on a Tokio runtime, then give both to the store:

```rust
use fictory_sqlx::SqlxStore;

let runtime = tokio::runtime::Builder::new_current_thread()
    .enable_all()
    .build()?;
let pool = runtime.block_on(
    sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:"),
)?;

let mut store = SqlxStore::new(pool, runtime);
store.register::<Post>();
let post = PostFactory::new().create(&mut store)?;
```

The store blocks on the runtime for each insert, so call it from a normal
thread, not from inside an async runtime. Create the pool on the same runtime;
an insert can hang if the pool uses a different runtime. Use `store.pool()` and
`store.runtime()` for queries after a factory run. The model needs
`#[derive(fictory::Factory)]` and a `SqlxModel` impl. The SQL table name must
match the fictory table name.

The store inserts through the pool, one row per call, so a factory run is not
one transaction. For all-or-nothing seeding, use a custom `Store` over a SQLx
transaction.

The adapter needs Rust 1.89. The test uses SQLite.

## License

MIT
