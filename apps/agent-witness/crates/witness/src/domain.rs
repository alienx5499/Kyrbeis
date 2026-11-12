//! Domain: value types with no IO and no async.
pub mod action;
pub mod at;
pub mod error;
pub mod hash64;
pub mod ids;
pub mod line;
pub mod path;
pub mod session;
pub use action::{AgentAction, Status};
pub use at::UtcSeconds;
pub use error::DomainError;
pub use hash64::Hash64;
pub use line::Line;
pub use path::PathField;
pub use session::{AgentSession, SessionError, SessionState};
