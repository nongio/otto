//! Agent Host Protocol (AHP) server.
//!
//! The normative specification is vendored under `spec/upstream/` at the
//! repository root; wire types come from the `ahp-types` crate pinned to the
//! same protocol version.

pub mod acp;
pub mod agent;
pub mod attached;
pub mod cli;
pub mod client;
pub mod codex;
pub mod codex_status;
pub mod config;
pub mod dialog;
pub mod elicitation;
pub mod facade;
pub mod herdr;
pub mod herdr_core;
pub mod herdr_look;
pub mod herdr_tools;
pub mod host;
pub mod i18n;
pub mod images;
pub mod opencode_status;
pub mod rpc;
pub mod server;
pub mod skills;
pub mod store;
pub mod uri;
pub mod vendors;
pub mod xdg;

pub use server::Server;
