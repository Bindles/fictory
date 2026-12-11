//! The store seam between factories and a data layer.

use crate::Result;
use std::any::Any;
use std::collections::BTreeMap;

/// A record that a [`Store`] can save.
///
/// A blanket implementation covers every `Clone + 'static` type. Do not
/// implement this trait by hand.
pub trait Record: Any {
    /// Clones the record into a box.
    fn clone_box(&self) -> Box<dyn Record>;

    /// Moves the boxed record into a plain `Any` box.
    fn into_any(self: Box<Self>) -> Box<dyn Any>;

    /// Returns the record as mutable `Any`.
    fn as_any_mut(&mut self) -> &mut (dyn Any + 'static);
}

impl<T: Any + Clone> Record for T {
    fn clone_box(&self) -> Box<dyn Record> {
        Box::new(self.clone())
    }

    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }

    fn as_any_mut(&mut self) -> &mut (dyn Any + 'static) {
        self
    }
}

/// A model that has a factory and a table name.
pub trait Model: Record + 'static {
    /// The table name the store uses, such as `"users"`.
    const TABLE: &'static str;
}

/// A model with a key that a child factory can use.
///
/// The `Factory` derive implements this trait when a field has
/// `#[factory(primary_key)]`.
pub trait HasKey {
    /// The key type.
    type Key: Clone;

    /// Returns the key.
    fn key(&self) -> Self::Key;
}

/// A place that saves records.
///
/// Implement this trait for your database or your ORM. The table name comes
/// from [`Model::TABLE`].
pub trait Store {
    /// Saves one record.
    ///
    /// The store can change the record, for example to set an id.
    fn insert(&mut self, table: &'static str, record: &mut dyn Record) -> Result<()>;
}

/// A store that keeps clones in memory.
///
/// It does not set ids. Use it in tests, examples and prototypes.
#[derive(Default)]
pub struct MemoryStore {
    tables: BTreeMap<&'static str, Vec<Box<dyn Any>>>,
}

impl MemoryStore {
    /// Makes an empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the number of rows in a table.
    pub fn count(&self, table: &str) -> usize {
        self.tables.get(table).map_or(0, Vec::len)
    }

    /// Returns all rows of a model's table.
    pub fn all<T: Model + Clone>(&self) -> Vec<T> {
        let Some(rows) = self.tables.get(T::TABLE) else {
            return Vec::new();
        };
        let mut values = Vec::with_capacity(rows.len());
        for row in rows {
            if let Some(value) = row.downcast_ref::<T>() {
                values.push(value.clone());
            }
        }
        values
    }

    /// Returns one row by position.
    pub fn get<T: Model + Clone>(&self, index: usize) -> Option<T> {
        let rows = self.tables.get(T::TABLE)?;
        rows.get(index)?.downcast_ref::<T>().cloned()
    }

    /// Returns true when no table has a row.
    pub fn is_empty(&self) -> bool {
        self.tables.values().all(Vec::is_empty)
    }
}

impl Store for MemoryStore {
    fn insert(&mut self, table: &'static str, record: &mut dyn Record) -> Result<()> {
        let row = record.clone_box();
        self.tables.entry(table).or_default().push(row.into_any());
        Ok(())
    }
}
