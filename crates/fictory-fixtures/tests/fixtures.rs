use fictory::{MemoryStore, Model, Record, Store};
use fictory_fixtures::{Error, Fixtures};

#[derive(Debug, Clone, PartialEq, serde::Deserialize, fictory::Factory)]
#[factory(table = "users")]
struct User {
    name: String,
    email: String,
}

#[derive(Debug, Clone, PartialEq, serde::Deserialize, fictory::Factory)]
#[factory(table = "teams")]
struct Team {
    #[factory(primary_key)]
    #[factory(default = 0)]
    id: u64,
    name: String,
}

#[derive(Debug, Clone, PartialEq, serde::Deserialize, fictory::Factory)]
#[factory(table = "members")]
struct Member {
    #[factory(primary_key)]
    #[factory(default = 0)]
    id: u64,
    team_id: u64,
    email: String,
}

#[derive(Default)]
struct Db {
    teams: Vec<Team>,
    members: Vec<Member>,
    next_id: u64,
}

impl Db {
    fn next_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
}

impl Store for Db {
    fn insert(&mut self, table: &'static str, record: &mut dyn Record) -> fictory::Result<()> {
        match table {
            "teams" => {
                let team = record
                    .as_any_mut()
                    .downcast_mut::<Team>()
                    .expect("team row");
                team.id = self.next_id();
                self.teams.push(team.clone());
            }
            "members" => {
                let member = record
                    .as_any_mut()
                    .downcast_mut::<Member>()
                    .expect("member row");
                member.id = self.next_id();
                self.members.push(member.clone());
            }
            other => {
                return Err(fictory::Error::Store {
                    table: other,
                    message: "unknown table".to_owned(),
                })
            }
        }
        Ok(())
    }
}

const FIXTURES: &str = r#"
[[users]]
name = "Ada Lovelace"
email = "ada@example.com"

[[users]]
name = "Alan Turing"
email = "alan@example.com"
"#;

const NAMED: &str = r#"
[teams.core]
id = 0
name = "Core"

[members.ada]
id = 0
email = "ada@example.com"
team_id = { ref = "teams.core" }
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
fn loads_named_rows() {
    let fixtures = Fixtures::from_toml_str(NAMED).unwrap();
    let mut store = MemoryStore::new();

    assert_eq!(fixtures.len("teams"), Some(1));
    assert_eq!(fixtures.len("members"), Some(1));
    assert_eq!(fixtures.records::<Team>("teams").unwrap()[0].name, "Core");
    assert_eq!(fixtures.seed::<Team>(&mut store).unwrap(), 1);
    assert_eq!(store.count("teams"), 1);
}

#[test]
fn seed_all_resolves_a_child_to_its_parent() {
    let fixtures = Fixtures::from_toml_str(NAMED).unwrap();
    let mut db = Db::default();

    let count = fixtures.seed_all::<(Team, Member)>(&mut db).unwrap();

    assert_eq!(count, 2);
    assert_eq!(db.teams.len(), 1);
    assert_eq!(db.members.len(), 1);
    assert_eq!(db.teams[0].id, 1);
    assert_eq!(db.members[0].id, 2);
    assert_eq!(db.members[0].team_id, db.teams[0].id);
}

#[test]
fn array_rows_cannot_be_referenced() {
    let fixtures = Fixtures::from_toml_str(
        r#"
[[teams]]
name = "First"

[[teams]]
name = "Second"

[members.ada]
email = "ada@example.com"
team_id = { ref = "teams.second" }
"#,
    )
    .unwrap();
    let mut db = Db::default();

    let error = fixtures.seed_all::<(Team, Member)>(&mut db).unwrap_err();

    // Array rows have no name, so a row cannot point to them.
    assert!(matches!(
        error,
        Error::UnknownFixtureRef { target, .. } if target == "teams.second"
    ));
}

#[test]
fn bad_reference_is_an_error() {
    let fixtures = Fixtures::from_toml_str(
        r#"
[members.ada]
email = "ada@example.com"
team_id = { ref = 3 }
"#,
    )
    .unwrap();

    let error = fixtures
        .seed_all::<(Team, Member)>(&mut Db::default())
        .unwrap_err();

    assert!(matches!(
        error,
        Error::InvalidFixtureRef { row, field }
            if row == "members.ada" && field == "team_id"
    ));
}

#[test]
fn unknown_reference_is_an_error() {
    let fixtures = Fixtures::from_toml_str(
        r#"
[members.ada]
email = "ada@example.com"
team_id = { ref = "teams.missing" }
"#,
    )
    .unwrap();

    let error = fixtures
        .seed_all::<(Team, Member)>(&mut Db::default())
        .unwrap_err();

    assert!(matches!(
        error,
        Error::UnknownFixtureRef { row, target }
            if row == "members.ada" && target == "teams.missing"
    ));
}

#[test]
fn reference_cycle_is_an_error() {
    let fixtures = Fixtures::from_toml_str(
        r#"
[members.a]
email = "a@example.com"
team_id = { ref = "members.b" }

[members.b]
email = "b@example.com"
team_id = { ref = "members.a" }
"#,
    )
    .unwrap();

    let error = fixtures
        .seed_all::<(Team, Member)>(&mut Db::default())
        .unwrap_err();

    assert!(matches!(error, Error::FixtureRefCycle { .. }));
}

#[test]
fn missing_model_type_is_an_error() {
    let fixtures = Fixtures::from_toml_str(NAMED).unwrap();
    let error = fixtures
        .seed_all::<(Member,)>(&mut Db::default())
        .unwrap_err();

    assert!(matches!(
        error,
        Error::NoFixtureType { table } if table == "teams"
    ));
}

#[test]
fn loads_a_fixture_file() {
    let path = std::env::temp_dir().join(format!("fictory-fixtures-{}.toml", std::process::id()));
    std::fs::write(&path, FIXTURES).unwrap();

    let fixtures = Fixtures::from_toml_file(&path).unwrap();
    assert_eq!(fixtures.len("users"), Some(2));

    std::fs::remove_file(&path).unwrap();
    let error = Fixtures::from_toml_file(&path).unwrap_err();
    assert!(matches!(error, Error::FixtureFile { .. }));
}

#[test]
fn unknown_table_is_an_error() {
    let fixtures = Fixtures::from_toml_str(FIXTURES).unwrap();
    let error = fixtures.records::<User>("posts").unwrap_err();

    assert!(matches!(
        error,
        Error::UnknownTable(table) if table == "posts"
    ));
}

#[test]
fn bad_shape_is_an_error() {
    let error = Fixtures::from_toml_str("users = 3").unwrap_err();

    assert!(matches!(
        error,
        Error::FixtureShape { table } if table == "users"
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
        Error::FixtureRow { row, .. } if row == "users row 1"
    ));
}

#[test]
fn named_decode_error_names_the_row() {
    let fixtures = Fixtures::from_toml_str("[teams.core]\nid = 0\nname = 3\n").unwrap();
    let error = fixtures.records::<Team>("teams").unwrap_err();

    assert!(matches!(
        error,
        Error::FixtureRow { row, .. } if row == "teams.core"
    ));
}

#[test]
fn records_does_not_resolve_references() {
    let fixtures = Fixtures::from_toml_str(NAMED).unwrap();
    let error = fixtures.records::<Member>("members").unwrap_err();

    assert!(matches!(
        error,
        Error::FixtureRefUnresolved { row } if row == "members.ada"
    ));
}

#[test]
fn bad_toml_is_an_error() {
    let error = Fixtures::from_toml_str("[[users]").unwrap_err();

    assert!(matches!(error, Error::InvalidToml { .. }));
}

#[test]
fn store_errors_are_wrapped() {
    struct Reject;

    impl Store for Reject {
        fn insert(&mut self, table: &'static str, _: &mut dyn Record) -> fictory::Result<()> {
            Err(fictory::Error::Store {
                table,
                message: "rejected".to_owned(),
            })
        }
    }

    let fixtures = Fixtures::from_toml_str(FIXTURES).unwrap();
    let error = fixtures.seed::<User>(&mut Reject).unwrap_err();

    assert!(matches!(
        error,
        Error::Store(fictory::Error::Store { table, message })
            if table == "users" && message == "rejected"
    ));
}
