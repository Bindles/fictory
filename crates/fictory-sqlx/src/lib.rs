//! The [`fictory::Store`] adapter for [SQLx](https://github.com/launchbadge/sqlx).
//!
//! SQLx is async and fictory's store is sync. The store blocks the current
//! thread on the Tokio runtime that you give it. Create the pool on that same
//! runtime, and call the store from a normal thread, not from inside an async
//! runtime. An insert can hang if the pool uses a different runtime.
//!
//! Each model says how to save itself:
//!
//! ```text
//! impl SqlxModel<Sqlite> for Post {
//!     async fn insert(&mut self, pool: &Pool<Sqlite>) -> Result<(), sqlx::Error> {
//!         self.id = sqlx::query_scalar("INSERT ... RETURNING id")
//!             .bind(&self.title)
//!             .fetch_one(pool)
//!             .await?;
//!         Ok(())
//!     }
//! }
//!
//! let mut store = SqlxStore::new(pool, runtime);
//! store.register::<Post>();
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use fictory::Record;
use sqlx::{Database, Pool};
use std::collections::HashMap;
use tokio::runtime::Runtime;

/// The function that saves one record with SQLx.
type Insert<DB> = fn(&mut dyn Record, &Pool<DB>, &Runtime) -> fictory::Result<()>;

/// A model that knows how to save itself with SQLx.
///
/// Implement this trait for each model. Use the same table name in the SQL as
/// [`fictory::Model::TABLE`]. Set the key in `insert`; SQLx does not assign it.
#[allow(async_fn_in_trait)]
pub trait SqlxModel<DB: Database>: fictory::Model {
    /// Saves the record and sets its key.
    async fn insert(&mut self, pool: &Pool<DB>) -> Result<(), sqlx::Error>;
}

/// A fictory store that saves records with SQLx.
///
/// The store owns a SQLx pool and the Tokio runtime that the pool uses. Each
/// insert blocks the current thread on that runtime.
pub struct SqlxStore<DB: Database> {
    pool: Pool<DB>,
    runtime: Runtime,
    inserters: HashMap<&'static str, Insert<DB>>,
}

impl<DB: Database> SqlxStore<DB> {
    /// Makes a store from a SQLx pool and the runtime that the pool uses.
    ///
    /// Create the pool on `runtime`. The store blocks on `runtime` for each
    /// insert. An insert can hang if the pool uses a different runtime.
    pub fn new(pool: Pool<DB>, runtime: Runtime) -> Self {
        Self {
            pool,
            runtime,
            inserters: HashMap::new(),
        }
    }

    /// Registers a model so fictory can insert its table.
    ///
    /// A later registration with the same table replaces the earlier one.
    pub fn register<T>(&mut self) -> &mut Self
    where
        T: fictory::Model + SqlxModel<DB>,
    {
        self.inserters.insert(T::TABLE, insert::<T, DB>);
        self
    }

    /// Returns the pool, for queries after a factory run.
    pub fn pool(&self) -> &Pool<DB> {
        &self.pool
    }

    /// Returns the runtime that the store blocks on.
    pub fn runtime(&self) -> &Runtime {
        &self.runtime
    }
}

impl<DB: Database> fictory::Store for SqlxStore<DB> {
    fn insert(&mut self, table: &'static str, record: &mut dyn Record) -> fictory::Result<()> {
        let insert = self
            .inserters
            .get(table)
            .copied()
            .ok_or_else(|| fictory::Error::Store {
                table,
                message: "no SQLx model is registered for this table; call `register::<T>()`"
                    .to_owned(),
            })?;
        insert(record, &self.pool, &self.runtime)
    }
}

/// Saves one downcast record with SQLx.
fn insert<T, DB>(record: &mut dyn Record, pool: &Pool<DB>, runtime: &Runtime) -> fictory::Result<()>
where
    T: fictory::Model + SqlxModel<DB>,
    DB: Database,
{
    let table = T::TABLE;
    let value = record
        .as_any_mut()
        .downcast_mut::<T>()
        .ok_or_else(|| fictory::Error::Store {
            table,
            message: "the record has a different model type".to_owned(),
        })?;
    runtime
        .block_on(<T as SqlxModel<DB>>::insert(value, pool))
        .map_err(|error| fictory::Error::Store {
            table,
            message: error.to_string(),
        })
}
