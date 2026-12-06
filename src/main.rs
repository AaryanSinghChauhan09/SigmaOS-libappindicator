// SPDX-License-Identifier: GPL-3.0-or-later
//! sigma-libappindicator — CLI entry point.
//!
//! Dispatches subcommands to the library `Tool` and fails fast on
//! unknown commands or missing arguments.

use sigmaos_libappindicator::{Tool, ToolError};
use std::process::ExitCode;

fn main() -> ExitCode {
    let tool = match Tool::new("sigma-libappindicator") {
        Ok(t) => t,
        Err(e) => {
            eprintln!("sigma-libappindicator: {e}");
            return ExitCode::from(2);
        }
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match tool.run(&arg_refs) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(ToolError::UnknownCommand(cmd)) => {
            eprintln!("sigma-libappindicator: unrecognized subcommand: {cmd}");
            eprintln!("usage: sigma-libappindicator <status|version|help>");
            ExitCode::from(2)
        }
        Err(e) => {
            eprintln!("sigma-libappindicator: {e}");
            ExitCode::from(2)
        }
    }
}
