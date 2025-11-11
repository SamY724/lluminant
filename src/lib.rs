pub mod bindings;
pub mod core;
pub mod game_theory;
pub mod io;
pub mod ml;
pub mod rendering;
pub mod scenarios;
pub mod utils;

// Re-export core types for convenience
pub use core::{Action, AgentInfo, Observation, Seed, StepResult, Timestep, World};

// Re-export commonly used components
pub use game_theory::{AuctionMechanism, PayoffMatrix, Strategy};

#[cfg(feature = "python")]
pub use bindings::python::*;
