//! Isoshards Mini: all the rules. The page, the film and the search run this same code.
//!
//! No dependencies. Builds natively (`isoshards-eval`, tests) and as WebAssembly (`isoshards-wasm`).

mod entities;
mod events;
mod game;
mod landing;
mod maths;
mod near;
mod orders;
mod rng;
mod route;
mod rules_json;
mod save;
mod stage;
mod step;
mod tables;
mod tape;
mod workers;
mod world;

pub use entities::*;
pub use events::*;
pub use game::*;
pub use landing::*;
pub(crate) use maths::*;
pub use near::*;
pub use rng::*;
pub(crate) use route::*;
pub use rules_json::rules_json;
pub use tables::*;
pub use tape::*;
pub use world::*;
