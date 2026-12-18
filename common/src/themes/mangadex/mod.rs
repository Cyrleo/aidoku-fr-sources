//! Shared MangaDex v5 API client, models, and Aidoku mappers.

pub mod client;
pub mod mapper;
pub mod models;
pub mod urls;

pub use mapper::*;
pub use models::*;
pub use urls::*;
