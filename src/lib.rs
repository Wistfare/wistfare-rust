//! Wistfare Serverless GPU Platform SDK for Rust.
//!
//! # Quick Start
//!
//! ```rust,no_run
//! use wistfare::{WistfareClient, Image};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), wistfare::Error> {
//!     let client = WistfareClient::new("your-api-token");
//!     let gpu_types = client.gpu_types().await?;
//!     println!("Available GPUs: {:?}", gpu_types);
//!     Ok(())
//! }
//! ```

pub mod client;
pub mod config;
pub mod context;
pub mod error;
pub mod image;
pub mod runner;

pub use client::WistfareClient;
pub use config::{FunctionConfig, ResourceSpec, ScalingSpec};
pub use context::Context;
pub use error::Error;
pub use image::Image;
