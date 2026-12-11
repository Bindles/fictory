use fictory::{Context, Error, MemoryStore, Model, Record, Store};

fn test_name(_ctx: &mut Context<'_, '_>) -> String {
    "Test User".to_owned()
}

#[derive(Debug, Clone, PartialEq, fictory::Factory)]
#[factory(table = "teams")]
struct Team {
    #[factory(primary_key)]
    #[factory(default = 0)]
    id: u64,
    #[factory(sequence = "team.name", format = "Team {}")]
    name: String,
}

#[derive(Debug, Clone, PartialEq, fictory::Factory)]
#[factory(table = "users")]
struct User {
    #[factory(default = 0)]
    id: u64,
    #[factory(sequence = "user.email", format = "user{}@example.com")]
    email: String,
    #[factory(with = test_name)]
    name: String,
    #[factory(default = true)]
    active: bool,
    #[factory(assoc = Team)]
    team: Team,
}

#[derive(Debug, Clone, fictory::Factory)]
#[factory(table = "tickets")]
struct Ticket {
    code: String,
}

#[derive(Debug, Clone, fictory::Factory)]
#[factory(table = "memberships")]
struct Membership {
    #[factory(default = 0)]
    id: u64,
    #[factory(belongs_to = Team)]
    team_id: u64,
}

#[derive(Debug, Clone, fictory::Factory)]
#[factory(table = "notes")]
struct Note {
    #[factory(with = |_ctx| "fixed note".to_owned())]
    text: String,
}

#[derive(Default)]
struct Db {
    users: Vec<User>,
    teams: Vec<Team>,
    memberships: Vec<Membership>,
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
            "users" => {
                let user = record
                    .as_any_mut()
                    .downcast_mut::<User>()
                    .expect("user row");
                user.id = self.next_id();
                self.users.push(user.clone());
            }
            "memberships" => {
                let membership = record
                    .as_any_mut()
                    .downcast_mut::<Membership>()
                    .expect("membership row");
                membership.id = self.next_id();
                self.memberships.push(membership.clone());
            }
            other => {
                return Err(Error::Store {
                    table: other,
                    message: "unknown table".to_owned(),
                })
            }
        }
        Ok(())
    }
}

#[test]
fn build_uses_defaults_and_overrides() {
    fictory::reset();
    let team = TeamFactory::new().build().unwrap();
    let user = UserFactory::new()
        .team(team.clone())
        .email("ada@example.com")
        .active(false)
        .build()
        .unwrap();

    assert_eq!(user.email, "ada@example.com");
    assert_eq!(user.name, "Test User");
    assert!(!user.active);
    assert_eq!(user.team, team);
}

#[test]
fn missing_field_is_an_error() {
    let error = TicketFactory::new().build().unwrap_err();
    assert!(matches!(
        error,
        Error::MissingField {
            model: "Ticket",
            field: "code"
        }
    ));

    let ticket = TicketFactory::new().code("T-1").build().unwrap();
    assert_eq!(ticket.code, "T-1");
}

#[test]
fn build_without_a_store_reports_no_store() {
    let error = UserFactory::new().build().unwrap_err();
    assert!(matches!(error, Error::NoStore));
}

#[test]
fn create_saves_associations_and_assigns_ids() {
    fictory::reset();
    let mut db = Db::default();
    let user = UserFactory::new().create(&mut db).unwrap();

    assert_eq!(db.teams.len(), 1);
    assert_eq!(db.users.len(), 1);
    assert_eq!(db.teams[0].id, 1);
    assert_eq!(user.id, 2);
    assert_eq!(user.team.id, 1);
    assert_eq!(db.users[0], user);
}

#[test]
fn belongs_to_creates_the_parent_and_uses_its_key() {
    fictory::reset();
    let mut db = Db::default();
    let membership = MembershipFactory::new().create(&mut db).unwrap();

    assert_eq!(db.teams.len(), 1);
    assert_eq!(db.memberships.len(), 1);
    assert_eq!(membership.team_id, db.teams[0].id);
    assert_eq!(membership.id, db.teams[0].id + 1);

    let fixed = MembershipFactory::new()
        .team_id(99_u64)
        .create(&mut db)
        .unwrap();
    assert_eq!(fixed.team_id, 99);
    assert_eq!(db.teams.len(), 1);
}

#[test]
fn with_accepts_a_closure() {
    let note = NoteFactory::new().build().unwrap();
    assert_eq!(note.text, "fixed note");
}

#[test]
fn sequences_are_named_and_reset() {
    fictory::reset();
    let mut db = Db::default();
    let first = UserFactory::new().create(&mut db).unwrap();
    let second = UserFactory::new().create(&mut db).unwrap();
    assert_eq!(first.email, "user1@example.com");
    assert_eq!(second.email, "user2@example.com");

    fictory::reset();
    let again = UserFactory::new().create(&mut db).unwrap();
    assert_eq!(again.email, "user1@example.com");
}

#[test]
fn create_many_builds_rows() {
    fictory::reset();
    let mut store = MemoryStore::new();
    let teams = TeamFactory::new().create_many(3, &mut store).unwrap();

    assert_eq!(teams.len(), 3);
    assert_eq!(store.count("teams"), 3);
    assert_eq!(teams[0].name, "Team 1");
    assert_eq!(teams[2].name, "Team 3");
}

#[test]
fn memory_store_returns_typed_rows() {
    fictory::reset();
    let mut store = MemoryStore::new();
    let made = TeamFactory::new().name("Core").create(&mut store).unwrap();

    assert_eq!(store.count("teams"), 1);
    assert!(!store.is_empty());
    assert_eq!(store.get::<Team>(0), Some(made.clone()));
    assert_eq!(store.all::<Team>(), vec![made]);
    assert_eq!(Team::TABLE, "teams");
}
