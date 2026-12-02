//! An abstract language for describing command usage.
//!
//! `usage_lang` separates the description of a command's usage from the way it
//! is rendered. A document describes commands, arguments, flags, subcommands
//! and free-form annotations; renderers decide whether to turn that structure
//! into plain text, colored terminal output or any other style.
//!
//! # Syntax
//!
//! A document is a sequence of sections. The first section is implicit and is
//! used for usage lines; the remaining sections are introduced by `:TITLE`.
//! A bare `:` line starts a new untitled section.
//!
//! ```text
//! {task} <subcommand> <title> [labels...] [--verbose|--quiet] "Manage tasks"
//!
//! :FLAGS
//! (-v|--verbose) "Show detailed output"
//! (-q|--quiet) "Suppress non-error output"
//!
//! :SUBCOMMANDS
//! {add|create} "Create a task"
//! {list} "List tasks"
//!
//! :
//! "Run `task --help` for more information"
//! ```
//!
//! Inside a usage line the following forms are recognized:
//!
//! - `{name|alias}`: command names.
//! - `<required>`, `[optional]`: positional arguments.
//! - `<required...>`, `[optional...]`: repeated positional arguments.
//! - `<fruits:apple|banana|orange>`: an argument with a fixed set of values.
//! - `--flag`, `-F`: flags.
//! - `-f,--flag`: a flag with a short and a long name.
//! - `<-F <required>>`, `[-f <required>]`: required or optional flags taking a
//!   value.
//! - `[--verbose|--quiet]`: mutually exclusive alternatives.
//!
//! Lines whose first non-whitespace character is `#` are comments. A quoted
//! string at the end of a line is the description of that entry; a line that
//! only contains a quoted string is an annotation.
//!
//! # Examples
//!
//! ```rust
//! use mingling::usage_lang::UsageLang;
//!
//! let usage: UsageLang = r#"{task} <title> "Create a task""#.parse().unwrap();
//! assert_eq!(usage.to_string(), "Create a task\n\nUsage: task <TITLE>");
//! ```

mod ast;
mod interpreter;
mod simple_displayer;

#[cfg(test)]
mod test;

pub use ast::{
    Argument, Flag, FlagEntry, Group, GroupMode, Item, Section, Subcommand, Usage, UsageLang,
    UsagePart,
};
pub use interpreter::InterpretError;
