//! TOML fixtures: stable records that you commit and load.

use crate::{Error, Model, Result, Store};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::path::Path;

/// A set of fixture rows, grouped by table.
#[derive(Debug, Clone, Default)]
pub struct Fixtures {
    tables: BTreeMap<String, Vec<toml::Value>>,
}

impl Fixtures {
    /// Loads fixtures from a TOML string.
    ///
    /// Each table is an array of tables:
    ///
    /// ```toml
    /// [[users]]
    /// name = "Ada"
    /// email = "ada@example.com"
    /// ```
    pub fn from_toml_str(input: &str) -> Result<Self> {
        let document: toml::Table =
            toml::from_str(input).map_err(|source| Error::InvalidToml { source })?;
        let mut tables = BTreeMap::new();
        for (table, value) in document {
            let rows = match value {
                toml::Value::Array(rows) => rows,
                _ => return Err(Error::FixtureShape { table }),
            };
            if rows.iter().any(|row| !row.is_table()) {
                return Err(Error::FixtureShape { table });
            }
            tables.insert(table, rows);
        }
        Ok(Self { tables })
    }

    /// Loads fixtures from a TOML file.
    pub fn from_toml_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let input = std::fs::read_to_string(path).map_err(|source| Error::FixtureFile {
            path: path.display().to_string(),
            source,
        })?;
        Self::from_toml_str(&input)
    }

    /// Returns the table names in order.
    pub fn tables(&self) -> impl Iterator<Item = &str> {
        self.tables.keys().map(String::as_str)
    }

    /// Returns the number of rows in a table.
    pub fn len(&self, table: &str) -> Option<usize> {
        self.tables.get(table).map(Vec::len)
    }

    /// Returns true when no table has a row.
    pub fn is_empty(&self) -> bool {
        self.tables.values().all(Vec::is_empty)
    }

    /// Turns a table into typed records.
    pub fn records<T>(&self, table: &str) -> Result<Vec<T>>
    where
        T: DeserializeOwned,
    {
        let rows = self
            .tables
            .get(table)
            .ok_or_else(|| Error::UnknownTable(table.to_owned()))?;
        rows.iter()
            .cloned()
            .map(|row| {
                row.try_into::<T>().map_err(|source| Error::FixtureRow {
                    table: table.to_owned(),
                    source,
                })
            })
            .collect()
    }

    /// Saves every row of a model's table with the store.
    ///
    /// Returns the number of saved rows.
    pub fn seed<T>(&self, store: &mut dyn Store) -> Result<usize>
    where
        T: DeserializeOwned + Model,
    {
        let rows = self.records::<T>(T::TABLE)?;
        let count = rows.len();
        for mut row in rows {
            store.insert(T::TABLE, &mut row)?;
        }
        Ok(count)
    }
}
