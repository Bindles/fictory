//! Test data factories for Rust.
//!
//! Fictory has a small core and separate crates:
//!
//! - This crate: factories, sequences and a [`Store`] seam.
//! - `fictory-derive`: the `#[derive(fictory::Factory)]` macro.
//! - `fictory-fixtures`: TOML fixtures.
//! - `fictory-fake`: optional fake values from the `fake` crate.
//!
//! Fixtures and fake values are separate crates. Neither depends on the
//! other, and the core has no TOML parser and no fake data.
//!
//! The core crate knows nothing about a web framework or a database. A store
//! adapter connects it to Iron, SQLx, Diesel or any other data layer.
//!
//! Seeds and sequences belong to the current thread. The test harness gives
//! each test its own thread, so tests do not share them. Call [`reset`] to
//! start a thread again.
//!
//! # Example
//!
//! ```
//! use fictory::MemoryStore;
//!
//! #[derive(Debug, Clone, fictory::Factory)]
//! #[factory(table = "users")]
//! struct User {
//!     #[factory(sequence = "email", format = "user{}@example.com")]
//!     email: String,
//!     #[factory(default = true)]
//!     active: bool,
//! }
//!
//! let mut store = MemoryStore::new();
//! let user = UserFactory::new().create(&mut store).unwrap();
//!
//! assert_eq!(user.email, "user1@example.com");
//! assert!(user.active);
//! assert_eq!(store.count("users"), 1);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod context;
pub mod error;
pub mod store;

pub use context::{reset, set_seed, with_context, Context, DEFAULT_SEED};
pub use error::{Error, Result};
pub use store::{HasKey, MemoryStore, Model, Record, Store};

#[cfg(feature = "derive")]
pub use fictory_derive::Factory;

/// The trait behind the `Factory` derive macro.
///
/// You do not call this trait directly. [`Context::create`] uses it to build
/// a default record for an association.
pub trait Factory: Model + Sized {
    /// Builds one record with the factory's defaults.
    fn factory_build(ctx: &mut Context<'_, '_>) -> Result<Self>;
}

pub use rand;
