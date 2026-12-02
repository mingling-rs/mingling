//! Example Usage Lang
//!
//! > This example demonstrates how to describe command help with the
//! > `usage_lang` module and render it from a `#[help]` function. The document
//! > lives in `usage.help` and is embedded with `include_str!`.
//!
//! Run
//! ```bash
//! cargo run --manifest-path examples/example-usage-lang/Cargo.toml --quiet -- task --help
//! ```
//!
//! Output:
//! ```plain
//! Manage tasks
//!
//! Usage: task <SUBCOMMAND> <TITLE> [LABELS ...] [--verbose | --quiet]
//!
//! Flags:
//!   -v, --verbose    Show detailed output
//!   -q, --quiet      Suppress non-error output
//!
//! Subcommands:
//!   add | create     Create a task
//!   list             List tasks
//!   remove           Delete a task
//!
//! Run `task --help` for more information
//! ```

use mingling::{
    macros::help, prelude::*, setup::BasicProgramSetup, usage_lang::UsageLang,
};

dispatcher!("task", EntryTask);

// Define help        _________ When the user passes `task --help`, the command
//                   /            runs this function instead of a chain/renderer.
#[help] //          vvvvvvvvv
fn help_task(_prev: EntryTask) -> RenderResult {
    let source = include_str!("../usage.help");
    match UsageLang::try_from(source) {
        Ok(usage) => usage.to_string().into(),
        Err(error) => format!("invalid usage.help: {error}").into(),
    }
}

fn main() {
    let mut program = ThisProgram::new();

    // `BasicProgramSetup` enables `--help` and the other built-in flags.
    program.with_setup(BasicProgramSetup);

    program.exec_and_exit();
}

gen_program!();
