use fictory_sqlx::{SqlxModel, SqlxStore};
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{Pool, Sqlite};

#[derive(Debug, Clone, sqlx::FromRow, fictory::Factory)]
#[factory(table = "posts")]
struct Post {
    #[factory(primary_key)]
    #[factory(default = 0)]
    id: i64,
    #[factory(sequence = "post.title", format = "Post {}")]
    title: String,
    #[factory(default = true)]
    published: bool,
}

impl SqlxModel<Sqlite> for Post {
    async fn insert(&mut self, pool: &Pool<Sqlite>) -> Result<(), sqlx::Error> {
        let id: i64 =
            sqlx::query_scalar("INSERT INTO posts (title, published) VALUES (?, ?) RETURNING id")
                .bind(&self.title)
                .bind(self.published)
                .fetch_one(pool)
                .await?;
        self.id = id;
        Ok(())
    }
}

#[test]
fn creates_a_row_and_finds_it_with_sqlx() {
    fictory::reset();

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let pool = runtime.block_on(async {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::query(
            "CREATE TABLE posts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL UNIQUE,
                published BOOLEAN NOT NULL
            )",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool
    });

    let mut store = SqlxStore::new(pool, runtime);
    store.register::<Post>();

    let post = PostFactory::new()
        .title("Hello SQLx")
        .create(&mut store)
        .unwrap();

    assert_eq!(post.id, 1);
    assert_eq!(post.title, "Hello SQLx");
    assert!(post.published);

    let found = store
        .runtime()
        .block_on(
            sqlx::query_as::<_, Post>("SELECT id, title, published FROM posts WHERE id = ?")
                .bind(post.id)
                .fetch_one(store.pool()),
        )
        .unwrap();

    assert_eq!(found.id, post.id);
    assert_eq!(found.title, "Hello SQLx");
    assert!(found.published);

    let error = PostFactory::new()
        .title("Hello SQLx")
        .create(&mut store)
        .unwrap_err();
    assert!(matches!(
        error,
        fictory::Error::Store { table: "posts", .. }
    ));
}

#[test]
fn an_unregistered_table_is_a_store_error() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let pool = runtime
        .block_on(
            SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:"),
        )
        .unwrap();
    let mut store = SqlxStore::new(pool, runtime);

    let error = fictory::Store::insert(&mut store, "posts", &mut PostStub)
        .expect_err("no model is registered");

    assert!(matches!(
        error,
        fictory::Error::Store { table: "posts", .. }
    ));
}

#[derive(Clone)]
struct PostStub;
