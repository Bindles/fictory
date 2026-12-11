//! Errors returned by fictory.

use thiserror::Error;

/// A fictory error.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// A required field has no override and no default.
    #[error("no value for `{model}.{field}`; set it with `.{field}(...)` or add a default")]
    MissingField {
        /// The model name.
        model: &'static str,
        /// The field name.
        field: &'static str,
    },

    /// A record needs a store, but none was given.
    #[error("no store is set; use `.create(&mut store)` or `with_context(Some(store), ...)`")]
    NoStore,

    /// The store rejected a record.
    #[error("the store rejected table `{table}`: {message}")]
    Store {
        /// The table name.
        table: &'static str,
        /// The store's message.
        message: String,
    },
}

/// A fictory result.
pub type Result<T> = std::result::Result<T, Error>;
