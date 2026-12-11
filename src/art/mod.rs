//! Procedural art: everything is drawn from primitives, no texture assets.

pub mod bascula;
pub mod borrow_checker;
pub mod boss;
pub mod bug;
pub mod despertador;
pub mod doc;
pub mod ferris;
pub mod grand_index;
pub mod jailer;
pub mod lich;
pub mod lupita;
pub mod olla;
pub mod palette;
pub mod particles;
pub mod pinata;
pub mod shape_golem;
pub mod tilde;
pub mod tiles;
pub mod unwrapper;
pub mod veleta;

pub use boss::{BossPose, draw_boss};
pub use bug::{BugPose, draw_bug};
pub use doc::{DocPose, Mood, draw_doc};
pub use ferris::{FerrisPose, draw_ferris};
pub use lupita::{LupitaPose, draw_lupita};
pub use tilde::{TildePose, draw_tilde};
