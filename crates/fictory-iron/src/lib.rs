//! The [`fictory::Store`] adapter for [Iron](https://github.com/Bindles/iron).
//!
//! Iron's database is async and fictory's store is sync, so the adapter runs
//! each insert on a private Tokio runtime. Call it from a normal thread, not
//! from inside an async runtime.
//!
//! Register every model that fictory may insert:
//!
//! ```text
//! let mut store = IronStore::new(Database::memory())?;
//! store.register::<Post>();
//! let post = PostFactory::new().create(&mut store)?;
//! ```
//!
//! The Iron table name must equal the fictory table name. For `Post`, both
//! are `posts`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use fictory::Record;
use iron::orm::{Database, Model as IronModel};
use std::collections::HashMap;
use tokio::runtime::Runtime;

/// The function that saves one record with Iron.
type Insert = fn(&mut dyn Record, &Database, &Runtime) -> fictory::Result<()>;

/// A fictory store that saves records with Iron's ORM.
///
/// Each insert blocks the current thread while Iron runs on a private Tokio
/// runtime. Use the store from a normal thread, not from inside an async
/// runtime.
pub struct IronStore {
    database: Database,
    runtime: Runtime,
    inserters: HashMap<String, Insert>,
}

impl IronStore {
    /// Makes a store for an Iron database.
    ///
    /// The store starts a private current-thread Tokio runtime. Returns an
    /// error when the runtime cannot start.
    pub fn new(database: Database) -> std::io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        Ok(Self {
            database,
            runtime,
            inserters: HashMap::new(),
        })
    }

    /// Registers a model so fictory can insert its table.
    ///
    /// The model needs both the Iron `Model` impl and the fictory `Model`
    /// impl. Its Iron table name must equal its fictory table name. A later
    /// registration with the same table replaces the earlier one.
    pub fn register<T>(&mut self) -> &mut Self
    where
        T: fictory::Model + IronModel,
    {
        self.inserters
            .insert(<T as IronModel>::table_name(), insert::<T>);
        self
    }

    /// Returns the Iron database, for queries after a factory run.
    pub fn database(&self) -> &Database {
        &self.database
    }
}

impl fictory::Store for IronStore {
    fn insert(&mut self, table: &'static str, record: &mut dyn Record) -> fictory::Result<()> {
        let insert = self
            .inserters
            .get(table)
            .copied()
            .ok_or_else(|| fictory::Error::Store {
                table,
                message: "no Iron model is registered for this table; call `register::<T>()` and make the Iron and fictory table names equal".to_owned(),
            })?;
        insert(record, &self.database, &self.runtime)
    }
}

/// Saves one downcast record with Iron and lets Iron assign the id.
fn insert<T>(record: &mut dyn Record, database: &Database, runtime: &Runtime) -> fictory::Result<()>
where
    T: fictory::Model + IronModel,
{
    let table = <T as fictory::Model>::TABLE;
    let value = record
        .as_any_mut()
        .downcast_mut::<T>()
        .ok_or_else(|| fictory::Error::Store {
            table,
            message: "the record has a different model type".to_owned(),
        })?;
    runtime
        .block_on(database.save(value))
        .map_err(|error| fictory::Error::Store {
            table,
            message: error.to_string(),
        })
}
