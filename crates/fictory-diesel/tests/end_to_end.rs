use diesel::connection::SimpleConnection;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use fictory_diesel::{DieselModel, DieselStore};

mod schema {
    diesel::table! {
        posts (id) {
            id -> Integer,
            title -> Text,
            published -> Bool,
        }
    }
}

use schema::posts;

#[derive(Debug, Clone, PartialEq, Queryable, Selectable, fictory::Factory)]
#[diesel(table_name = posts)]
#[factory(table = "posts")]
struct Post {
    #[factory(primary_key)]
    #[factory(default = 0)]
    id: i32,
    #[factory(sequence = "post.title", format = "Post {}")]
    title: String,
    #[factory(default = true)]
    published: bool,
}

#[derive(Insertable)]
#[diesel(table_name = posts)]
struct NewPost<'a> {
    title: &'a str,
    published: bool,
}

impl DieselModel<SqliteConnection> for Post {
    fn insert(&mut self, connection: &mut SqliteConnection) -> Result<(), diesel::result::Error> {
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

#[test]
fn creates_a_row_and_finds_it_with_diesel() {
    fictory::reset();

    let mut connection = SqliteConnection::establish(":memory:").unwrap();
    connection
        .batch_execute(
            "CREATE TABLE posts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL UNIQUE,
                published BOOLEAN NOT NULL
            )",
        )
        .unwrap();

    let mut store = DieselStore::new(connection);
    store.register::<Post>();

    let post = PostFactory::new()
        .title("Hello Diesel")
        .create(&mut store)
        .unwrap();

    assert_eq!(post.id, 1);
    assert_eq!(post.title, "Hello Diesel");
    assert!(post.published);

    let found = posts::table
        .find(post.id)
        .first::<Post>(store.connection_mut())
        .unwrap();

    assert_eq!(found, post);

    let error = PostFactory::new()
        .title("Hello Diesel")
        .create(&mut store)
        .unwrap_err();
    assert!(matches!(
        error,
        fictory::Error::Store { table: "posts", .. }
    ));
}

#[test]
fn an_unregistered_table_is_a_store_error() {
    let connection = SqliteConnection::establish(":memory:").unwrap();
    let mut store = DieselStore::new(connection);

    let error = fictory::Store::insert(&mut store, "posts", &mut PostStub)
        .expect_err("no model is registered");

    assert!(matches!(
        error,
        fictory::Error::Store { table: "posts", .. }
    ));
}

#[derive(Clone)]
struct PostStub;
