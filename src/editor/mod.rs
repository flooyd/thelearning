//! The in-game code editor.
//!
//! - [`buffer`]: text model (cursor, selection, undo, auto-indent, pairing). Pure.
//! - [`highlight`]: Rust syntax tokenizer. Pure.
//! - [`repeat`]: key auto-repeat timing. Pure.
//! - [`widget`]: macroquad input + rendering on top of the above.

pub mod buffer;
pub mod highlight;
pub mod repeat;
pub mod widget;

pub use buffer::{Buffer, Pos};
pub use widget::{EditorView, draw_code};
