//! 128-bit identifiers, name validation, and UTF-8 string manipulation utilities.
//!
//! # Example
//!
//! ```
//! use bezotcorp_common::Id128;
//!
//! let id = Id128::new(1, None, None);
//! let encoded = id.to_hex();
//! let decoded = Id128::from_hex(&encoded).unwrap();
//!
//! assert_eq!(id, decoded);
//! ```

pub mod common_id;
pub mod custom_uuid;
pub mod error_type;
pub mod id_error;
pub mod name;
pub mod string_manipulate;

#[cfg(test)]
mod tests;

pub use bezotcorp_time::timestamp_utils::format_timestamp;
pub use common_id::CommonID;
pub use custom_uuid::Id128;
pub use error_type::ErrorType;
pub use id_error::IdError;
pub use name::Name;
pub use string_manipulate::{trim_lossy, truncate_utf8};
