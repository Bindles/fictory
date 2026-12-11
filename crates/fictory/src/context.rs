//! The build context: sequences, the random source and the store.

use crate::{Error, Result, Store};
use rand::rngs::StdRng;
use rand::SeedableRng;
use std::cell::RefCell;
use std::collections::HashMap;

/// The seed used when the process starts and after [`reset`].
pub const DEFAULT_SEED: u64 = 0x5EED_F1C7_0A11_7E57;

struct State {
    seed: u64,
    sequences: HashMap<String, u64>,
    rng: StdRng,
}

impl State {
    fn new(seed: u64) -> Self {
        Self {
            seed,
            sequences: HashMap::new(),
            rng: StdRng::seed_from_u64(seed),
        }
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::new(DEFAULT_SEED));
}

/// Sets the seed for this thread and starts the sequences again at 1.
pub fn set_seed(seed: u64) {
    STATE.with(|cell| *cell.borrow_mut() = State::new(seed));
}

/// Returns the current seed for this thread.
pub fn seed() -> u64 {
    STATE.with(|cell| cell.borrow().seed)
}

/// Starts again with [`DEFAULT_SEED`] and empty sequences.
pub fn reset() {
    set_seed(DEFAULT_SEED);
}

/// Runs a closure with a [`Context`] for this thread.
///
/// Pass a store when a factory may create associations.
pub fn with_context<R>(
    store: Option<&mut dyn Store>,
    f: impl FnOnce(&mut Context<'_, '_>) -> R,
) -> R {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let mut ctx = Context {
            state: &mut state,
            store,
        };
        f(&mut ctx)
    })
}

/// The state one build uses.
///
/// A context gives a factory its sequences, its random source and, when
/// present, the store for associations.
pub struct Context<'a, 's> {
    state: &'a mut State,
    store: Option<&'s mut dyn Store>,
}

impl Context<'_, '_> {
    /// Takes the next value of a named sequence. The first value is 1.
    pub fn next_sequence(&mut self, name: &str) -> u64 {
        let next = self.state.sequences.entry(name.to_owned()).or_insert(0);
        *next += 1;
        *next
    }

    /// Takes the next value of a named sequence and turns it into a value.
    pub fn sequence<T>(&mut self, name: &str, f: impl FnOnce(u64) -> T) -> T {
        f(self.next_sequence(name))
    }

    /// Returns the random source, seeded from [`set_seed`].
    ///
    /// `fictory-fake` uses this source. You can also use it with `rand`.
    pub fn rng(&mut self) -> &mut StdRng {
        &mut self.state.rng
    }

    /// Returns the seed of this context.
    pub fn seed(&self) -> u64 {
        self.state.seed
    }

    /// Saves one record with the store.
    ///
    /// Returns [`Error::NoStore`] when the context has no store.
    pub fn insert<T>(&mut self, value: &mut T) -> Result<()>
    where
        T: crate::Model,
    {
        let store = self.store.as_mut().ok_or(Error::NoStore)?;
        store.insert(T::TABLE, value)
    }

    /// Builds and saves a record with its default factory.
    ///
    /// This is how an association gets a parent record.
    pub fn create<T>(&mut self) -> Result<T>
    where
        T: crate::Factory,
    {
        let mut value = T::factory_build(self)?;
        self.insert(&mut value)?;
        Ok(value)
    }
}
