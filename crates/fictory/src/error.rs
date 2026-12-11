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

    /// The fixture file has no table with this name.
    #[error("fixture table `{0}` is not in the file")]
    UnknownTable(String),

    /// The fixture file is not valid TOML.
    #[error("the fixture file is not valid TOML: {source}")]
    InvalidToml {
        /// The parser error.
        #[source]
        source: toml::de::Error,
    },

    /// A fixture table is not an array of tables.
    #[error(
        "fixture table `{table}` must be an array of tables; write `[[{table}]]` for each row"
    )]
    FixtureShape {
        /// The table name.
        table: String,
    },

    /// A fixture row does not match the model.
    #[error("fixture row in `{table}` does not match the model: {source}")]
    FixtureRow {
        /// The table name.
        table: String,
        /// The parser error.
        #[source]
        source: toml::de::Error,
    },

    /// The fixture file could not be read.
    #[error("could not read fixture file `{path}`: {source}")]
    FixtureFile {
        /// The file path.
        path: String,
        /// The file error.
        #[source]
        source: std::io::Error,
    },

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
