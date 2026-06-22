/// FPS measurement subsystem.
///
/// Re-exports the public surface so the rest of the codebase can write
/// `use crate::fps::{FrameHistory, FpsStats, FrameSource, default_source}`
/// without caring about the internal module layout.
pub mod collector;
#[cfg(windows)]
pub mod etw;
pub mod history;
pub mod stats;

pub use collector::{default_source, FrameSource};
pub use history::{FpsStats, FrameHistory};
