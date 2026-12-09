//! Procedural art: everything is drawn from primitives, no texture assets.

pub mod borrow_checker;
pub mod boss;
pub mod bug;
pub mod doc;
pub mod ferris;
pub mod jailer;
pub mod palette;
pub mod particles;
pub mod shape_golem;
pub mod tiles;

pub use boss::{BossPose, draw_boss};
pub use bug::{BugPose, draw_bug};
pub use doc::{DocPose, Mood, draw_doc};
pub use ferris::{FerrisPose, draw_ferris};
