//! Recording use cases: the session that lays audio on the timeline, the
//! recorder thread that feeds it, the library of finished recordings and
//! the port to the voice rooms.

pub(crate) mod layer_track;
pub mod library;
mod library_files;
#[cfg(test)]
mod library_tests;
pub mod recorder;
pub mod rooms;
pub mod session;
#[cfg(test)]
mod session_tests;
#[cfg(test)]
mod test_support;
