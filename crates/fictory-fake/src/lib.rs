//! Fake values for fictory, powered by the [`fake`] crate.
//!
//! Every function takes a [`fictory::Context`] and uses its seeded random
//! source. The same seed gives the same values.
//!
//! Most values are not unique. For a deterministic email or user name, use
//! [`sequenced_email`] or [`sequenced_username`]. Their uniqueness is per
//! thread, between resets. Add a database unique index when you need a hard
//! guarantee across threads or runs.
//!
//! Only English is enabled in this version. More languages can come later as
//! build features.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use fake::Fake;
use fictory::Context;

/// Returns a full name, such as `"Ada Lovelace"`.
pub fn name(ctx: &mut Context<'_, '_>) -> String {
    fake::faker::name::en::Name().fake_with_rng(ctx.rng())
}

/// Returns a first name.
pub fn first_name(ctx: &mut Context<'_, '_>) -> String {
    fake::faker::name::en::FirstName().fake_with_rng(ctx.rng())
}

/// Returns a last name.
pub fn last_name(ctx: &mut Context<'_, '_>) -> String {
    fake::faker::name::en::LastName().fake_with_rng(ctx.rng())
}

/// Returns one word.
pub fn word(ctx: &mut Context<'_, '_>) -> String {
    fake::faker::lorem::en::Word().fake_with_rng(ctx.rng())
}

/// Returns one sentence.
pub fn sentence(ctx: &mut Context<'_, '_>) -> String {
    fake::faker::lorem::en::Sentence(4..12).fake_with_rng(ctx.rng())
}

/// Returns one paragraph.
pub fn paragraph(ctx: &mut Context<'_, '_>) -> String {
    fake::faker::lorem::en::Paragraph(3..6).fake_with_rng(ctx.rng())
}

/// Returns an email that is unique on this thread between resets.
///
/// The value combines a random word with a named sequence. Two calls on one
/// thread differ. Two threads can produce the same email, so add a unique
/// index in the database for a hard guarantee.
pub fn sequenced_email(ctx: &mut Context<'_, '_>) -> String {
    let slug = slug(ctx);
    let next = ctx.next_sequence("fake.email");
    format!("{slug}{next}@example.com")
}

/// Returns a user name that is unique on this thread between resets.
///
/// The value combines a random word with a named sequence. Two calls on one
/// thread differ. Two threads can produce the same name, so add a unique
/// index in the database for a hard guarantee.
pub fn sequenced_username(ctx: &mut Context<'_, '_>) -> String {
    let slug = slug(ctx);
    let next = ctx.next_sequence("fake.username");
    format!("{slug}{next}")
}

fn slug(ctx: &mut Context<'_, '_>) -> String {
    let word: String = fake::faker::lorem::en::Word().fake_with_rng(ctx.rng());
    let slug: String = word
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if slug.is_empty() {
        "user".to_owned()
    } else {
        slug
    }
}
