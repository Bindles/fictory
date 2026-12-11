use fictory::MemoryStore;

#[derive(Debug, Clone, fictory::Factory)]
#[factory(table = "posts")]
struct Post {
    #[factory(sequence = "post.slug", format = "post-{}")]
    slug: String,
    #[factory(with = fictory_fake::sentence)]
    title: String,
    #[factory(with = fictory_fake::paragraph)]
    body: String,
}

fn main() -> fictory::Result<()> {
    fictory::set_seed(42);

    let mut store = MemoryStore::new();
    let posts = PostFactory::new().create_many(3, &mut store)?;

    for post in &posts {
        println!("{} - {} ({} chars)", post.slug, post.title, post.body.len());
    }
    println!("{} posts in the store", store.count("posts"));

    Ok(())
}
