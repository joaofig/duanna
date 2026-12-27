//! Duanna: a chat-style desktop UI, structured as MVVM on top of GPUI.
//!
//! - [`models`]: plain data, no GPUI types.
//! - [`view_models`]: GPUI entities holding state and commands; they call
//!   `cx.notify()` when they change.
//! - [`views`]: render view model state and forward user input to commands.

pub mod models;
pub mod view_models;
pub mod views;
