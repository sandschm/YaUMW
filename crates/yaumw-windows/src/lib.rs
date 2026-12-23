//! Everything that has to talk to Windows directly.
//!
//! The other crates forbid `unsafe` code. This one keeps it in a few small
//! modules with safe functions.

pub mod credentials;
pub mod packaged;
pub mod process;
pub mod shell;
pub mod signature;
mod text;
pub mod winget;
