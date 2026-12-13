//! Shared Praxis coding-workspace protocol.

pub mod access;
pub mod approval;
pub mod conversation;
pub mod core;
pub mod device;
pub mod environment;
pub mod event;
pub mod execution;
pub mod management;
#[cfg(feature = "management-axum")]
pub mod management_axum;
pub mod node;
pub mod principal;
pub mod projection;
pub mod relay;
pub mod run;
pub mod runtime;
pub mod snapshot;
pub mod workspace;
pub mod workspace_io;

pub use access::*;
pub use approval::*;
pub use conversation::*;
pub use core::*;
pub use device::*;
pub use environment::*;
pub use event::*;
pub use execution::*;
pub use management::*;
pub use node::*;
pub use principal::*;
pub use projection::*;
pub use relay::*;
pub use run::*;
pub use runtime::*;
pub use snapshot::*;
pub use workspace::*;
pub use workspace_io::*;

pub const PROTOCOL_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PROTOCOL_MAJOR: u16 = 9;
pub const PROTOCOL_MINOR: u16 = 6;
pub const PROTOCOL_PATCH: u16 = 0;
pub const RUNTIME_WORKSPACES_PATH: &str = "/workspaces";
pub const RUNTIME_SERVICE_PORT: u16 = 3000;
