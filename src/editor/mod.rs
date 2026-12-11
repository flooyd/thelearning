//! The in-game code editor.
//!
//! - [`buffer`]: text model (cursor, selection, undo, auto-indent, pairing). Pure.
//! - [`highlight`]: Rust syntax tokenizer. Pure.
//! - [`analysis`]: code assist (hover, go to definition, references, completion). Pure.
//! - [`stdlib`]: what the editor knows about keywords and `std`, by Book section. Pure.
//! - [`repeat`]: key auto-repeat timing. Pure.
//! - [`widget`]: macroquad input + rendering on top of the above.

pub mod analysis;
pub mod buffer;
pub mod highlight;
pub mod repeat;
pub mod stdlib;
pub mod widget;

pub use buffer::{Buffer, Pos};
pub use widget::{EditorView, draw_code};
