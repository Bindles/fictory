//! TOML fixtures: stable records that you commit and load.
//!
//! A file has one section for each table. A section is an array of tables, or
//! a group of named rows. Use named rows when another row points to them:
//!
//! ```toml
//! [teams.core]
//! id = 0
//! name = "Core"
//!
//! [users.ada]
//! id = 0
//! name = "Ada"
//! team_id = { ref = "teams.core" }
//! ```
//!
//! A row has every field of the model. `id = 0` is a placeholder here, because
//! the store sets the key when it saves the row.
//!
//! [`Fixtures::seed_all`] saves the parent before the child and replaces the
//! reference with the parent's key. Rows with no references work as before:
//!
//! ```toml
//! [[users]]
//! name = "Ada"
//! email = "ada@example.com"
//! ```

use fictory::{HasKey, Model, Store};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use thiserror::Error;

/// A fixture error.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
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

    /// A fictory store rejected a row.
    #[error(transparent)]
    Store(#[from] fictory::Error),
}

/// A fixture result.
pub type Result<T> = std::result::Result<T, Error>;

/// The function that saves one row and returns its key.
type Insert = fn(&toml::Value, &str, &mut dyn Store) -> Result<toml::Value>;

/// One row of a fixture table.
#[derive(Debug, Clone)]
struct Row {
    name: Option<String>,
    value: toml::Value,
}

/// A row that `seed_all` will save.
struct Node {
    table: &'static str,
    label: String,
    name: Option<String>,
    value: toml::Value,
    insert: Insert,
    refs: Vec<ResolvedRef>,
    deps: Vec<usize>,
}

/// A reference in a row, before the target is found.
struct Ref {
    field: String,
    target: String,
}

/// A reference with the row that it points to.
struct ResolvedRef {
    field: String,
    dep: usize,
}

/// The state of a row during the ordering pass.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    New,
    Open,
    Done,
}

/// A set of fixture rows, grouped by table.
#[derive(Debug, Clone, Default)]
pub struct Fixtures {
    tables: BTreeMap<String, Vec<Row>>,
}

impl Fixtures {
    /// Loads fixtures from a TOML string.
    ///
    /// A table is an array of tables, or a group of named rows:
    ///
    /// ```toml
    /// [[users]]
    /// name = "Ada"
    /// email = "ada@example.com"
    ///
    /// [teams.core]
    /// name = "Core"
    /// ```
    ///
    /// A row has every field of the model. When the store sets the key,
    /// write a placeholder for it, such as `id = 0`, or add
    /// `#[serde(default)]` to that field.
    pub fn from_toml_str(input: &str) -> Result<Self> {
        let document: toml::Table =
            toml::from_str(input).map_err(|source| Error::InvalidToml { source })?;
        let mut tables = BTreeMap::new();
        for (table, value) in document {
            let rows = match value {
                toml::Value::Array(rows) => {
                    let mut out = Vec::with_capacity(rows.len());
                    for row in rows {
                        if !row.is_table() {
                            return Err(Error::FixtureShape { table });
                        }
                        out.push(Row {
                            name: None,
                            value: row,
                        });
                    }
                    out
                }
                toml::Value::Table(rows) => {
                    let mut out = Vec::with_capacity(rows.len());
                    for (name, row) in rows {
                        if !row.is_table() {
                            return Err(Error::FixtureShape {
                                table: table.clone(),
                            });
                        }
                        out.push(Row {
                            name: Some(name),
                            value: row,
                        });
                    }
                    out
                }
                _ => return Err(Error::FixtureShape { table }),
            };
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
    ///
    /// This does not resolve `{ ref = "table.name" }` values. A row with a
    /// reference returns [`Error::FixtureRefUnresolved`]; use
    /// [`Fixtures::seed_all`] for rows with references.
    pub fn records<T>(&self, table: &str) -> Result<Vec<T>>
    where
        T: DeserializeOwned,
    {
        let rows = self
            .tables
            .get(table)
            .ok_or_else(|| Error::UnknownTable(table.to_owned()))?;
        let mut records = Vec::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            let label = row_label(table, row.name.as_deref(), index);
            if !refs_in(&row.value, &label)?.is_empty() {
                return Err(Error::FixtureRefUnresolved { row: label });
            }
            let value = row
                .value
                .clone()
                .try_into::<T>()
                .map_err(|source| Error::FixtureRow { row: label, source })?;
            records.push(value);
        }
        Ok(records)
    }

    /// Saves every row of a model's table with the store.
    ///
    /// Returns the number of saved rows. This does not resolve
    /// `{ ref = "table.name" }` values. Use [`Fixtures::seed_all`] for rows
    /// with references.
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

    /// Saves every row with the store and resolves references.
    ///
    /// Give the model types as a tuple, in any order:
    ///
    /// ```text
    /// let count = fixtures.seed_all::<(Team, Member)>(&mut store)?;
    /// ```
    ///
    /// A parent is saved before its child, even when the child table comes
    /// first in the file. Each `{ ref = "table.name" }` becomes the key of
    /// the named row after the store saves it. Every model in the tuple needs
    /// a key from `#[factory(primary_key)]`.
    ///
    /// A parent is saved before its child. Outside that dependency, named
    /// rows are visited in name order and array rows in file order.
    ///
    /// Returns the number of saved rows.
    pub fn seed_all<S: FixtureSet>(&self, store: &mut dyn Store) -> Result<usize> {
        let by_table: BTreeMap<&'static str, FixtureType> = S::fixture_types()
            .into_iter()
            .map(|entry| (entry.table, entry))
            .collect();

        let mut nodes: Vec<Node> = Vec::new();
        for (table, rows) in &self.tables {
            let entry = by_table
                .get(table.as_str())
                .ok_or_else(|| Error::NoFixtureType {
                    table: table.clone(),
                })?;
            for (index, row) in rows.iter().enumerate() {
                nodes.push(Node {
                    table: entry.table,
                    label: row_label(table, row.name.as_deref(), index),
                    name: row.name.clone(),
                    value: row.value.clone(),
                    insert: entry.insert,
                    refs: Vec::new(),
                    deps: Vec::new(),
                });
            }
        }

        let mut by_name: BTreeMap<(String, String), usize> = BTreeMap::new();
        for (index, node) in nodes.iter().enumerate() {
            if let Some(name) = &node.name {
                by_name.insert((node.table.to_owned(), name.clone()), index);
            }
        }

        for node in &mut nodes {
            let refs = refs_in(&node.value, &node.label)?;
            let mut resolved = Vec::with_capacity(refs.len());
            let mut deps = Vec::with_capacity(refs.len());
            for reference in refs {
                let (table, name) =
                    split_target(&reference.target).ok_or_else(|| Error::InvalidFixtureRef {
                        row: node.label.clone(),
                        field: reference.field.clone(),
                    })?;
                let dep = by_name
                    .get(&(table.to_owned(), name.to_owned()))
                    .copied()
                    .ok_or_else(|| Error::UnknownFixtureRef {
                        row: node.label.clone(),
                        target: reference.target.clone(),
                    })?;
                deps.push(dep);
                resolved.push(ResolvedRef {
                    field: reference.field,
                    dep,
                });
            }
            node.refs = resolved;
            node.deps = deps;
        }

        let mut marks = vec![Mark::New; nodes.len()];
        let mut order = Vec::with_capacity(nodes.len());
        for index in 0..nodes.len() {
            visit(index, &nodes, &mut marks, &mut order)?;
        }

        let mut keys: Vec<Option<toml::Value>> = vec![None; nodes.len()];
        for index in order {
            let node = &nodes[index];
            let mut value = node.value.clone();
            {
                let table = value
                    .as_table_mut()
                    .expect("a fixture row is always a table");
                for reference in &node.refs {
                    let key = keys[reference.dep]
                        .as_ref()
                        .expect("a parent row is saved before its child");
                    table.insert(reference.field.clone(), key.clone());
                }
            }
            let key = (node.insert)(&value, &node.label, &mut *store)?;
            keys[index] = Some(key);
        }

        Ok(nodes.len())
    }
}

/// A model that [`Fixtures::seed_all`] can save.
///
/// A type is a fixture model when it is a [`Model`] with a `Deserialize`
/// impl and a key from [`HasKey`]. The `Factory` derive gives [`Model`] and,
/// when a field has `#[factory(primary_key)]`, [`HasKey`]. Derive
/// `Deserialize` on the model too. The key must serialize to a TOML value;
/// numbers and strings work.
pub trait FixtureModel: Model + DeserializeOwned + HasKey {
    #[doc(hidden)]
    fn insert_fixture(value: &toml::Value, row: &str, store: &mut dyn Store)
        -> Result<toml::Value>;
}

impl<T> FixtureModel for T
where
    T: Model + DeserializeOwned + HasKey,
    T::Key: Serialize,
{
    fn insert_fixture(
        value: &toml::Value,
        row: &str,
        store: &mut dyn Store,
    ) -> Result<toml::Value> {
        let mut record: T = value
            .clone()
            .try_into()
            .map_err(|source| Error::FixtureRow {
                row: row.to_owned(),
                source,
            })?;
        store.insert(T::TABLE, &mut record)?;
        toml::Value::try_from(T::key(&record)).map_err(|source| Error::FixtureKey {
            table: T::TABLE.to_owned(),
            source,
        })
    }
}

/// One model type in a [`FixtureSet`].
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct FixtureType {
    table: &'static str,
    insert: Insert,
}

impl FixtureType {
    fn of<T: FixtureModel>() -> Self {
        Self {
            table: T::TABLE,
            insert: |value, row, store| T::insert_fixture(value, row, store),
        }
    }
}

/// A tuple of model types for [`Fixtures::seed_all`].
///
/// Tuples of one to twelve types implement this trait and list their model
/// types:
///
/// ```text
/// fixtures.seed_all::<(Team, Member)>(&mut store)?;
/// ```
pub trait FixtureSet {
    #[doc(hidden)]
    fn fixture_types() -> Vec<FixtureType>;
}

macro_rules! fixture_set {
    ($($model:ident),+) => {
        impl<$($model: FixtureModel),+> FixtureSet for ($($model,)+) {
            fn fixture_types() -> Vec<FixtureType> {
                vec![$(FixtureType::of::<$model>()),+]
            }
        }
    };
}

fixture_set!(A);
fixture_set!(A, B);
fixture_set!(A, B, C);
fixture_set!(A, B, C, D);
fixture_set!(A, B, C, D, E);
fixture_set!(A, B, C, D, E, F);
fixture_set!(A, B, C, D, E, F, G);
fixture_set!(A, B, C, D, E, F, G, H);
fixture_set!(A, B, C, D, E, F, G, H, I);
fixture_set!(A, B, C, D, E, F, G, H, I, J);
fixture_set!(A, B, C, D, E, F, G, H, I, J, K);
fixture_set!(A, B, C, D, E, F, G, H, I, J, K, L);

/// Makes the label that a fixture error shows.
fn row_label(table: &str, name: Option<&str>, index: usize) -> String {
    match name {
        Some(name) => format!("{table}.{name}"),
        None => format!("{table} row {}", index + 1),
    }
}

/// Finds the references in the top level of a row.
fn refs_in(value: &toml::Value, label: &str) -> Result<Vec<Ref>> {
    let table = value.as_table().expect("a fixture row is always a table");
    let mut refs = Vec::new();
    for (field, value) in table {
        let Some(inner) = value.as_table() else {
            continue;
        };
        if !inner.contains_key("ref") {
            continue;
        }
        let Some(target) = inner.get("ref").and_then(toml::Value::as_str) else {
            return Err(Error::InvalidFixtureRef {
                row: label.to_owned(),
                field: field.clone(),
            });
        };
        if inner.len() != 1 {
            return Err(Error::InvalidFixtureRef {
                row: label.to_owned(),
                field: field.clone(),
            });
        }
        refs.push(Ref {
            field: field.clone(),
            target: target.to_owned(),
        });
    }
    Ok(refs)
}

/// Splits `teams.core` into the table and the row name.
fn split_target(target: &str) -> Option<(&str, &str)> {
    let (table, name) = target.split_once('.')?;
    if table.is_empty() || name.is_empty() {
        return None;
    }
    Some((table, name))
}

/// Puts the row after every row that it points to.
fn visit(index: usize, nodes: &[Node], marks: &mut [Mark], order: &mut Vec<usize>) -> Result<()> {
    match marks[index] {
        Mark::Done => return Ok(()),
        Mark::Open => {
            return Err(Error::FixtureRefCycle {
                row: nodes[index].label.clone(),
            });
        }
        Mark::New => marks[index] = Mark::Open,
    }
    for dep in &nodes[index].deps {
        visit(*dep, nodes, marks, order)?;
    }
    marks[index] = Mark::Done;
    order.push(index);
    Ok(())
}
