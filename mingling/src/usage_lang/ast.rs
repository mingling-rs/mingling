use std::str::FromStr;

use super::interpreter::{InterpretError, interpret};

/// A parsed usage language document.
///
/// A document is an ordered list of [`Section`]s. The first section normally
/// holds the usage lines of the described command, while later sections hold
/// flags, subcommands and annotations.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UsageLang {
    /// Sections in source order.
    pub sections: Vec<Section>,
}

impl TryFrom<&str> for UsageLang {
    type Error = InterpretError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        interpret(value)
    }
}

impl TryFrom<String> for UsageLang {
    type Error = InterpretError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        interpret(&value)
    }
}

impl TryFrom<&String> for UsageLang {
    type Error = InterpretError;

    fn try_from(value: &String) -> Result<Self, Self::Error> {
        interpret(value)
    }
}

impl FromStr for UsageLang {
    type Err = InterpretError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        interpret(s)
    }
}

/// A region of a usage language document.
///
/// Sections are introduced by `:TITLE` lines. The implicit first section has
/// no title; a bare `:` line starts another untitled section.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Section {
    /// Section title, or `None` for the implicit first section and for
    /// sections introduced by a bare `:`.
    pub title: Option<String>,
    /// Items in source order.
    pub items: Vec<Item>,
}

/// An entry inside a [`Section`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// A usage line.
    Usage(Usage),
    /// A flag declaration from a `:FLAGS` section.
    Flag(FlagEntry),
    /// A subcommand declaration from a `:SUBCOMMANDS` section.
    Subcommand(Subcommand),
    /// A free-form annotation line.
    Text(String),
}

/// A usage line.
///
/// The first usage line of the first section is the overall command shape; its
/// [`description`](Self::description) is shown before the rendered usage.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Usage {
    /// Command names from `{name|alias}`.
    pub commands: Vec<String>,
    /// Positional arguments and flags in source order.
    pub parts: Vec<UsagePart>,
    /// Quoted description at the end of the line.
    pub description: Option<String>,
}

/// One element of a usage shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsagePart {
    /// A positional argument.
    Argument(Argument),
    /// A flag.
    Flag(Flag),
    /// A grouped sequence or set of alternatives.
    Group(Group),
}

/// A positional argument.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Argument {
    /// Placeholder name, for example `to` in `<to...>`.
    pub name: String,
    /// Allowed values from `name:a|b|c`; empty means any value is accepted.
    pub values: Vec<String>,
    /// Whether the argument is required, which corresponds to being enclosed
    /// in `<>` rather than `[]`.
    pub required: bool,
    /// Whether the argument is marked with `...`.
    pub multiple: bool,
}

/// A flag.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Flag {
    /// Short name without the leading `-`.
    pub short: Option<String>,
    /// Long name without the leading `--`.
    pub long: Option<String>,
    /// Value accepted by the flag.
    pub argument: Option<Argument>,
    /// Whether the flag is required, which corresponds to being enclosed in
    /// `<>` rather than `[]` in a usage line.
    pub required: bool,
    /// Whether the flag or its value is marked with `...`.
    pub multiple: bool,
}

/// A group of usage parts.
///
/// Groups are produced for bracketed alternatives such as
/// `[--loud|--silence]` and for bracketed sequences containing more than one
/// part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// How the grouped parts relate to each other.
    pub mode: GroupMode,
    /// Whether the group is required, which corresponds to being enclosed in
    /// `<>` rather than `[]`.
    pub required: bool,
    /// Whether the group is marked with `...`.
    pub multiple: bool,
    /// Grouped parts.
    pub parts: Vec<UsagePart>,
}

/// The relationship between the parts of a [`Group`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupMode {
    /// All parts appear together.
    Sequence,
    /// Exactly one of the parts appears.
    Alternatives,
}

/// A flag declaration in a `:FLAGS` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlagEntry {
    /// The declared flag.
    pub flag: Flag,
    /// Quoted description at the end of the line.
    pub description: Option<String>,
}

/// A subcommand declaration in a `:SUBCOMMANDS` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subcommand {
    /// Command names from `{name|alias}`.
    pub names: Vec<String>,
    /// Quoted description at the end of the line.
    pub description: Option<String>,
}
