//! Application logic, independent of how it is delivered.
//!
//! FreeTube's own file is the only place that says which channel is in which profile. This crate
//! reads its text, lays a [plan](Change) of changes over it, and says what to append to the file.
//! Whoever calls it reads and writes the file.

mod file;
mod order;
mod plan;
mod review;

pub use file::{ChannelId, ProfileId};
pub use plan::Change;
pub use review::{Profile, ProfilesError, Review, Subscription, change, lines_to_save, review};

/// Most channels a profile may have before FreeTube stops asking YouTube directly.
///
/// Up to version 0.24, FreeTube switches to RSS once a profile has 125 channels.
pub const CHANNEL_LIMIT: usize = 124;
