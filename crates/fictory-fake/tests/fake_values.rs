use fictory::MemoryStore;
use fictory_fake::{name, paragraph, sentence, sequenced_email};

#[derive(Debug, Clone, fictory::Factory)]
#[factory(table = "posts")]
struct Post {
    #[factory(sequence = "post.slug", format = "post-{}")]
    slug: String,
    #[factory(with = fictory_fake::sentence)]
    title: String,
    #[factory(with = fictory_fake::name)]
    author: String,
    #[factory(with = fictory_fake::sequenced_email)]
    email: String,
}

#[test]
fn same_seed_gives_same_values() {
    fictory::set_seed(77);
    let first = fictory::with_context(None, name);

    fictory::set_seed(77);
    let second = fictory::with_context(None, name);

    assert_eq!(first, second);
}

#[test]
fn values_are_not_empty() {
    fictory::reset();
    fictory::with_context(None, |ctx| {
        assert!(!name(ctx).is_empty());
        assert!(!sentence(ctx).is_empty());
        assert!(!paragraph(ctx).is_empty());
        assert!(!sequenced_email(ctx).is_empty());
    });
}

#[test]
fn sequenced_email_is_stable_for_a_seed() {
    fictory::set_seed(5);
    let first = fictory::with_context(None, sequenced_email);
    let second = fictory::with_context(None, sequenced_email);
    assert_ne!(first, second);

    fictory::set_seed(5);
    let again = fictory::with_context(None, sequenced_email);
    assert_eq!(first, again);
}

#[test]
fn sequenced_email_uses_a_sequence() {
    fictory::reset();
    let mut store = MemoryStore::new();

    let first = PostFactory::new().create(&mut store).unwrap();
    let second = PostFactory::new().create(&mut store).unwrap();

    assert_ne!(first.email, second.email);
    assert!(first.email.ends_with("@example.com"));
    assert!(!first.title.is_empty());
    assert!(!first.author.is_empty());
    assert_eq!(first.slug, "post-1");
    assert_eq!(second.slug, "post-2");
    assert_eq!(store.count("posts"), 2);
}
