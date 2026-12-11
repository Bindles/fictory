use fictory::{Fixtures, MemoryStore, Model};

#[derive(Debug, Clone, PartialEq, serde::Deserialize, fictory::Factory)]
#[factory(table = "users")]
struct User {
    name: String,
    email: String,
}

const FIXTURES: &str = r#"
[[users]]
name = "Ada Lovelace"
email = "ada@example.com"

[[users]]
name = "Alan Turing"
email = "alan@example.com"
"#;

#[test]
fn loads_typed_rows() {
    let fixtures = Fixtures::from_toml_str(FIXTURES).unwrap();

    assert_eq!(fixtures.tables().collect::<Vec<_>>(), vec!["users"]);
    assert_eq!(fixtures.len("users"), Some(2));
    assert!(!fixtures.is_empty());

    let users = fixtures.records::<User>("users").unwrap();
    assert_eq!(users.len(), 2);
    assert_eq!(users[0].name, "Ada Lovelace");
    assert_eq!(users[1].email, "alan@example.com");
}

#[test]
fn seeds_a_store() {
    let fixtures = Fixtures::from_toml_str(FIXTURES).unwrap();
    let mut store = MemoryStore::new();

    let count = fixtures.seed::<User>(&mut store).unwrap();

    assert_eq!(count, 2);
    assert_eq!(store.count(User::TABLE), 2);
    assert_eq!(store.all::<User>()[1].email, "alan@example.com");
}

#[test]
fn unknown_table_is_an_error() {
    let fixtures = Fixtures::from_toml_str(FIXTURES).unwrap();
    let error = fixtures.records::<User>("posts").unwrap_err();

    assert!(matches!(
        error,
        fictory::Error::UnknownTable(table) if table == "posts"
    ));
}

#[test]
fn bad_shape_is_an_error() {
    let error = Fixtures::from_toml_str("users = 3").unwrap_err();

    assert!(matches!(
        error,
        fictory::Error::FixtureShape { table } if table == "users"
    ));
}

#[test]
fn bad_row_is_an_error() {
    let fixtures = Fixtures::from_toml_str(
        r#"
[[users]]
name = 3
email = "ada@example.com"
"#,
    )
    .unwrap();
    let error = fixtures.records::<User>("users").unwrap_err();

    assert!(matches!(
        error,
        fictory::Error::FixtureRow { table, .. } if table == "users"
    ));
}

#[test]
fn bad_toml_is_an_error() {
    let error = Fixtures::from_toml_str("[[users]").unwrap_err();

    assert!(matches!(error, fictory::Error::InvalidToml { .. }));
}
