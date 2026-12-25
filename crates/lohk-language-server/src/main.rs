//! `lohk-language-server`: Lohk's language server as a program, speaking LSP over its standard input and output, as
//! VS Code and other editors run it (D7, D199).
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![warn(clippy::pedantic)]

use std::process::ExitCode;

use lohk_language_server::{Server, read_message, write_message};

fn main() -> ExitCode {
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    let mut server = Server::new();
    loop {
        let message = match read_message(&mut input) {
            Ok(Some(message)) => message,
            Ok(None) => return ExitCode::SUCCESS,
            Err(problem) => {
                eprintln!("lohk-language-server: {problem}");
                return ExitCode::FAILURE;
            }
        };
        for reply in server.handle(&message) {
            if write_message(&mut output, &reply).is_err() {
                return ExitCode::FAILURE;
            }
        }
        if server.finished {
            return ExitCode::SUCCESS;
        }
    }
}
