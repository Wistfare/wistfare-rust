//! Container runner: HTTP server that hosts functions inside Wistfare containers.

pub mod server;

pub use server::{start_server, RunnerConfig};
