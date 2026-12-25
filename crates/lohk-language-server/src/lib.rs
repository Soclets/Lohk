//! Lohk's language server (D7, D189 to D201, D206 to D208): a library a host's own editor builds in and hands its
//! doors (D199), and the program other editors, VS Code among them, run, which speaks LSP (the Language Server
//! Protocol) over its standard input and output and reads `.d.lohk` files for a game's doors.
//!
//! Everything it says about a script comes from Lohk's own library, checking the script as a run does, so the editor
//! and a run never disagree about one (D196).
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![warn(clippy::pedantic)]

pub mod analysis;
pub mod colour;
pub mod complete;
pub mod features;
pub mod files;
pub mod json;
pub mod server;
pub mod text;

pub use analysis::{Analysis, Doorset};
pub use json::Json;
pub use server::Server;

/// LSP's framing, from Lohk's library, which the debugger's DAP shares.
pub use lohk::json::{read_message, write_message};
