//! Diesel/SQLite persistence layer.

pub mod connection;
pub mod apkmirror;
pub mod fdroid;
pub mod googleplay;
pub mod hybridanalysis;
pub mod package_cache;
pub mod virustotal;

// Keep models and schema as flat re-exports (schema.rs is Diesel-generated)
pub mod models {
    pub use crate::models::*;
}
pub mod schema {
    pub use crate::schema::*;
}
