use fictory_iron::IronStore;
use iron::orm::{Database, Model as IronModel};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, fictory::Factory, iron::Model)]
#[factory(table = "posts")]
struct Post {
    #[factory(primary_key)]
    #[factory(default = None)]
    id: Option<i64>,
    #[factory(sequence = "post.title", format = "Post {}")]
    title: String,
    #[factory(default = true)]
    published: bool,
}

#[test]
fn creates_a_row_and_finds_it_with_iron() {
    fictory::reset();

    let mut store = IronStore::new(Database::memory()).unwrap();
    store.register::<Post>();

    let post = PostFactory::new()
        .title("Hello Iron")
        .create(&mut store)
        .unwrap();

    assert_eq!(post.id, Some(1));
    assert_eq!(post.title, "Hello Iron");
    assert!(post.published);

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let found = runtime
        .block_on(Post::find(store.database(), post.id.unwrap()))
        .unwrap();

    assert_eq!(found.id, post.id);
    assert_eq!(found.title, "Hello Iron");
    assert!(found.published);
}

#[test]
fn an_unregistered_table_is_a_store_error() {
    let mut store = IronStore::new(Database::memory()).unwrap();

    let error = fictory::Store::insert(&mut store, "posts", &mut PostStub)
        .expect_err("no model is registered");

    assert!(matches!(
        error,
        fictory::Error::Store { table: "posts", .. }
    ));
}

#[derive(Clone)]
struct PostStub;
