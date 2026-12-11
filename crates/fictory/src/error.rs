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

    /// A fixture table is not an array of tables or a group of named rows.
    #[error(
        "fixture table `{table}` must be an array of tables (`[[{table}]]`) or a table of named rows (`[{table}.name]`)"
    )]
    FixtureShape {
        /// The table name.
        table: String,
    },

    /// A fixture row does not match the model.
    #[error("fixture row `{row}` does not match the model: {source}")]
    FixtureRow {
        /// The row label, such as `users.ada` or `users row 2`.
        row: String,
        /// The parser error.
        #[source]
        source: toml::de::Error,
    },

    /// A row has a reference that `records` and `seed` cannot resolve.
    #[error("fixture row `{row}` has a foreign-key reference; use `seed_all` to resolve it")]
    FixtureRefUnresolved {
        /// The row label, such as `users.ada`.
        row: String,
    },

    /// A fixture reference does not have the shape `{ ref = "table.name" }`.
    #[error(
        "fixture row `{row}` has a bad reference in `{field}`; write `{{ ref = \"table.name\" }}`"
    )]
    InvalidFixtureRef {
        /// The row, such as `users.ada`.
        row: String,
        /// The field with the reference.
        field: String,
    },

    /// A fixture reference points to a row with no name.
    #[error("fixture row `{row}` points to `{target}`, but no named fixture row has that name")]
    UnknownFixtureRef {
        /// The row, such as `users.ada`.
        row: String,
        /// The reference target, such as `teams.core`.
        target: String,
    },

    /// Fixture rows point to each other in a circle.
    #[error("fixture row `{row}` is part of a reference cycle")]
    FixtureRefCycle {
        /// One row in the cycle.
        row: String,
    },

    /// A fixture table has no model type for `seed_all`.
    #[error(
        "no model type is given for fixture table `{table}`; add it to the tuple in `seed_all`"
    )]
    NoFixtureType {
        /// The table name.
        table: String,
    },

    /// A row key cannot become a fixture value.
    #[error("could not use the key of a row in `{table}` as a fixture value: {source}")]
    FixtureKey {
        /// The table name.
        table: String,
        /// The serializer error.
        #[source]
        source: toml::ser::Error,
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
