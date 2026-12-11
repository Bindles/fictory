//! The [`fictory::Store`] adapter for [Diesel](https://diesel.rs).
//!
//! Diesel is sync, so the store owns the connection and saves each record on
//! it.
//!
//! Each model says how to save itself:
//!
//! ```text
//! impl DieselModel<SqliteConnection> for Post {
//!     fn insert(&mut self, connection: &mut SqliteConnection)
//!         -> Result<(), diesel::result::Error>
//!     {
//!         self.id = diesel::insert_into(posts::table)
//!             .values(&NewPost { ... })
//!             .returning(posts::id)
//!             .get_result(connection)?;
//!         Ok(())
//!     }
//! }
//!
//! let mut store = DieselStore::new(connection);
//! store.register::<Post>();
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use diesel::Connection;
use fictory::Record;
use std::collections::HashMap;

/// The function that saves one record with Diesel.
type Insert<C> = fn(&mut dyn Record, &mut C) -> fictory::Result<()>;

/// A model that knows how to save itself with Diesel.
///
/// Implement this trait for each model. Use the same table name in Diesel as
/// [`fictory::Model::TABLE`]. Set the key in `insert`; Diesel does not assign
/// it for you.
pub trait DieselModel<C: Connection>: fictory::Model {
    /// Saves the record and sets its key.
    fn insert(&mut self, connection: &mut C) -> Result<(), diesel::result::Error>;
}

/// A fictory store that saves records with Diesel.
pub struct DieselStore<C: Connection> {
    connection: C,
    inserters: HashMap<&'static str, Insert<C>>,
}

impl<C: Connection> DieselStore<C> {
    /// Makes a store for a Diesel connection.
    pub fn new(connection: C) -> Self {
        Self {
            connection,
            inserters: HashMap::new(),
        }
    }

    /// Registers a model so fictory can insert its table.
    ///
    /// A later registration with the same table replaces the earlier one.
    pub fn register<T>(&mut self) -> &mut Self
    where
        T: fictory::Model + DieselModel<C>,
    {
        self.inserters.insert(T::TABLE, insert::<T, C>);
        self
    }

    /// Returns the connection, for queries after a factory run.
    pub fn connection(&self) -> &C {
        &self.connection
    }

    /// Returns the connection as mutable, for queries after a factory run.
    pub fn connection_mut(&mut self) -> &mut C {
        &mut self.connection
    }

    /// Returns the connection and drops the store.
    pub fn into_connection(self) -> C {
        self.connection
    }
}

impl<C: Connection> fictory::Store for DieselStore<C> {
    fn insert(&mut self, table: &'static str, record: &mut dyn Record) -> fictory::Result<()> {
        let insert = self
            .inserters
            .get(table)
            .copied()
            .ok_or_else(|| fictory::Error::Store {
                table,
                message: "no Diesel model is registered for this table; call `register::<T>()`"
                    .to_owned(),
            })?;
        insert(record, &mut self.connection)
    }
}

/// Saves one downcast record with Diesel.
fn insert<T, C>(record: &mut dyn Record, connection: &mut C) -> fictory::Result<()>
where
    T: fictory::Model + DieselModel<C>,
    C: Connection,
{
    let table = T::TABLE;
    let value = record
        .as_any_mut()
        .downcast_mut::<T>()
        .ok_or_else(|| fictory::Error::Store {
            table,
            message: "the record has a different model type".to_owned(),
        })?;
    T::insert(value, connection).map_err(|error| fictory::Error::Store {
        table,
        message: error.to_string(),
    })
}
