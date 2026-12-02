use std::fmt::{self, Display, Formatter};

use super::ast::{
    Argument, Flag, FlagEntry, Group, GroupMode, Item, Section, Subcommand, Usage, UsageLang,
    UsagePart,
};

/// An error produced while interpreting a usage language document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterpretError {
    /// One-based line number where the error was detected.
    pub line: usize,
    /// Human-readable description of the problem.
    pub message: String,
}

impl InterpretError {
    fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

impl Display for InterpretError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for InterpretError {}

/// Interprets a usage language document.
pub(super) fn interpret(input: &str) -> Result<UsageLang, InterpretError> {
    let mut sections = Vec::new();
    let mut current = Section::default();

    for (index, raw_line) in input.lines().enumerate() {
        let line_number = index + 1;
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some(rest) = line.strip_prefix(':') {
            let title = rest.trim();
            push_section(&mut sections, current);
            current = Section {
                title: (!title.is_empty()).then(|| title.to_string()),
                items: Vec::new(),
            };
            continue;
        }

        current
            .items
            .push(parse_item(line, current.title.as_deref(), line_number)?);
    }

    push_section(&mut sections, current);
    Ok(UsageLang { sections })
}

fn push_section(sections: &mut Vec<Section>, section: Section) {
    if section.title.is_some() || !section.items.is_empty() {
        sections.push(section);
    }
}

fn parse_item(line: &str, title: Option<&str>, line_number: usize) -> Result<Item, InterpretError> {
    if line.starts_with('"') {
        let (text, rest) = parse_quoted(line, line_number)?;
        if !rest.trim().is_empty() {
            return Err(InterpretError::new(
                line_number,
                "unexpected content after the quoted text",
            ));
        }
        return Ok(Item::Text(text));
    }

    if title.is_some_and(|title| title.eq_ignore_ascii_case("FLAGS")) {
        return Ok(Item::Flag(parse_flag_entry(line, line_number)?));
    }

    if title.is_some_and(|title| title.eq_ignore_ascii_case("SUBCOMMANDS")) {
        return Ok(Item::Subcommand(parse_subcommand(line, line_number)?));
    }

    if line.starts_with('{') {
        return Ok(Item::Usage(parse_usage(line, line_number)?));
    }

    if line.starts_with('(') {
        return Ok(Item::Flag(parse_flag_entry(line, line_number)?));
    }

    Err(InterpretError::new(
        line_number,
        format!(
            "expected a usage line, flag declaration, subcommand declaration or quoted text, found `{line}`"
        ),
    ))
}

fn parse_usage(line: &str, line_number: usize) -> Result<Usage, InterpretError> {
    let (shape, description) = split_description(line, line_number)?;
    let shape = shape.trim();
    if shape.is_empty() {
        return Err(InterpretError::new(
            line_number,
            "a usage line must start with a command name",
        ));
    }

    let (commands, rest) = parse_command_names(shape, line_number)?;
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return Err(InterpretError::new(
            line_number,
            "expected whitespace after the command names",
        ));
    }

    let tokens = tokenize(rest, line_number)?;
    let parts = parse_top_level_parts(&tokens, line_number)?;

    Ok(Usage {
        commands,
        parts,
        description,
    })
}

fn parse_subcommand(line: &str, line_number: usize) -> Result<Subcommand, InterpretError> {
    let (shape, description) = split_description(line, line_number)?;
    let shape = shape.trim();
    if shape.is_empty() {
        return Err(InterpretError::new(
            line_number,
            "a subcommand declaration must start with a command name",
        ));
    }

    let (names, rest) = parse_command_names(shape, line_number)?;
    if !rest.trim().is_empty() {
        return Err(InterpretError::new(
            line_number,
            "unexpected content after the subcommand names",
        ));
    }

    Ok(Subcommand { names, description })
}

fn parse_flag_entry(line: &str, line_number: usize) -> Result<FlagEntry, InterpretError> {
    let (shape, description) = split_description(line, line_number)?;
    let shape = shape.trim();
    let Some(inner) = shape
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
    else {
        return Err(InterpretError::new(
            line_number,
            "a flag declaration must be enclosed in parentheses",
        ));
    };

    let tokens = tokenize(inner, line_number)?;
    let mut aliases = Vec::new();
    let mut argument_tokens = Vec::new();
    let mut saw_argument = false;

    for token in &tokens {
        if !saw_argument && (token.starts_with('-') || token == "|") {
            aliases.push(token.as_str());
        } else {
            saw_argument = true;
            argument_tokens.push(token.as_str());
        }
    }

    if aliases.is_empty() {
        return Err(InterpretError::new(
            line_number,
            "a flag declaration needs at least one flag name",
        ));
    }

    let mut short = None;
    let mut long = None;
    for alias in aliases {
        if alias == "|" {
            continue;
        }
        let (alias_short, alias_long) = parse_flag_names(alias, line_number)?;
        merge_flag_names(&mut short, alias_short, "short", line_number)?;
        merge_flag_names(&mut long, alias_long, "long", line_number)?;
    }

    let Some(argument_token) = argument_tokens.first() else {
        return Ok(FlagEntry {
            flag: Flag {
                short,
                long,
                argument: None,
                required: false,
                multiple: false,
            },
            description,
        });
    };

    if argument_tokens.len() > 1 {
        return Err(InterpretError::new(
            line_number,
            "a flag declaration accepts at most one argument",
        ));
    }

    let (base, ellipsis) = strip_ellipsis(argument_token);
    let Some(inner) = base
        .strip_prefix('<')
        .and_then(|rest| rest.strip_suffix('>'))
    else {
        return Err(InterpretError::new(
            line_number,
            "a flag argument must be enclosed in `<>`",
        ));
    };

    if !is_single_argument(inner.trim()) {
        return Err(InterpretError::new(
            line_number,
            "a flag argument must be a single argument",
        ));
    }

    let mut argument = parse_argument_atom(inner.trim(), true, line_number)?;
    let multiple = ellipsis || argument.multiple;
    argument.multiple = false;

    Ok(FlagEntry {
        flag: Flag {
            short,
            long,
            argument: Some(argument),
            required: false,
            multiple,
        },
        description,
    })
}

fn merge_flag_names(
    target: &mut Option<String>,
    incoming: Option<String>,
    kind: &str,
    line_number: usize,
) -> Result<(), InterpretError> {
    let Some(incoming) = incoming else {
        return Ok(());
    };
    if target.is_some() {
        return Err(InterpretError::new(
            line_number,
            format!("a flag cannot declare more than one {kind} name"),
        ));
    }
    *target = Some(incoming);
    Ok(())
}

fn parse_top_level_parts(
    tokens: &[String],
    line_number: usize,
) -> Result<Vec<UsagePart>, InterpretError> {
    if tokens.iter().any(|token| token == "|") {
        let parts = parse_alternatives(tokens, false, line_number)?;
        return Ok(vec![UsagePart::Group(Group {
            mode: GroupMode::Alternatives,
            required: true,
            multiple: false,
            parts,
        })]);
    }

    tokens
        .iter()
        .map(|token| parse_part_token(token, false, line_number))
        .collect()
}

fn parse_part_token(
    token: &str,
    allow_bare_argument: bool,
    line_number: usize,
) -> Result<UsagePart, InterpretError> {
    let (base, ellipsis) = strip_ellipsis(token);
    if base.is_empty() {
        return Err(InterpretError::new(
            line_number,
            "an empty usage part is not allowed",
        ));
    }

    if let Some(inner) = base
        .strip_prefix('<')
        .and_then(|rest| rest.strip_suffix('>'))
    {
        return parse_bounded(inner, true, ellipsis, line_number);
    }

    if let Some(inner) = base
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        return parse_bounded(inner, false, ellipsis, line_number);
    }

    if base.starts_with('(') {
        return Err(InterpretError::new(
            line_number,
            "parenthesized flag declarations are only valid in a `:FLAGS` section",
        ));
    }

    if base.starts_with('{') {
        return Err(InterpretError::new(
            line_number,
            "command names are only valid at the start of a line",
        ));
    }

    if base.starts_with('-') {
        let (short, long) = parse_flag_names(base, line_number)?;
        return Ok(UsagePart::Flag(Flag {
            short,
            long,
            argument: None,
            required: true,
            multiple: ellipsis,
        }));
    }

    if allow_bare_argument {
        let mut argument = parse_argument_atom(base, true, line_number)?;
        argument.multiple |= ellipsis;
        return Ok(UsagePart::Argument(argument));
    }

    Err(InterpretError::new(
        line_number,
        format!("expected an argument or flag, found `{token}`"),
    ))
}

fn parse_bounded(
    inner: &str,
    required: bool,
    multiple: bool,
    line_number: usize,
) -> Result<UsagePart, InterpretError> {
    let inner = inner.trim();
    if inner.is_empty() {
        return Err(InterpretError::new(
            line_number,
            "an empty group is not allowed",
        ));
    }

    if is_single_argument(inner) {
        let mut argument = parse_argument_atom(inner, required, line_number)?;
        argument.multiple |= multiple;
        return Ok(UsagePart::Argument(argument));
    }

    let tokens = tokenize(inner, line_number)?;
    if tokens.is_empty() {
        return Err(InterpretError::new(
            line_number,
            "an empty group is not allowed",
        ));
    }

    if tokens.iter().any(|token| token == "|") {
        let parts = parse_alternatives(&tokens, true, line_number)?;
        return Ok(UsagePart::Group(Group {
            mode: GroupMode::Alternatives,
            required,
            multiple,
            parts,
        }));
    }

    let parts = tokens
        .iter()
        .map(|token| parse_part_token(token, true, line_number))
        .collect::<Result<Vec<_>, _>>()?;

    finish_sequence(parts, required, multiple, line_number)
}

fn parse_alternatives(
    tokens: &[String],
    allow_bare_argument: bool,
    line_number: usize,
) -> Result<Vec<UsagePart>, InterpretError> {
    let mut alternatives = Vec::new();
    let mut current = Vec::new();

    for token in tokens {
        if token == "|" {
            if current.is_empty() {
                return Err(InterpretError::new(
                    line_number,
                    "an alternative cannot be empty",
                ));
            }
            alternatives.push(parse_sequence(&current, allow_bare_argument, line_number)?);
            current.clear();
        } else {
            current.push(token.as_str());
        }
    }

    if current.is_empty() {
        return Err(InterpretError::new(
            line_number,
            "an alternative cannot be empty",
        ));
    }
    alternatives.push(parse_sequence(&current, allow_bare_argument, line_number)?);

    Ok(alternatives)
}

fn parse_sequence(
    tokens: &[&str],
    allow_bare_argument: bool,
    line_number: usize,
) -> Result<UsagePart, InterpretError> {
    let parts = tokens
        .iter()
        .map(|token| parse_part_token(token, allow_bare_argument, line_number))
        .collect::<Result<Vec<_>, _>>()?;

    finish_sequence(parts, true, false, line_number)
}

fn finish_sequence(
    mut parts: Vec<UsagePart>,
    required: bool,
    multiple: bool,
    line_number: usize,
) -> Result<UsagePart, InterpretError> {
    if parts.is_empty() {
        return Err(InterpretError::new(
            line_number,
            "an empty group is not allowed",
        ));
    }

    if parts.len() == 1 {
        // UNWRAP: the length was checked above, so there is exactly one part.
        let mut part = parts.pop().expect("length checked");
        set_required(&mut part, required);
        set_multiple(&mut part, multiple);
        return Ok(part);
    }

    if let [UsagePart::Flag(flag), UsagePart::Argument(argument)] = parts.as_slice()
        && flag.argument.is_none()
    {
        let mut flag = flag.clone();
        let mut argument = argument.clone();
        flag.required = required;
        flag.multiple |= multiple || argument.multiple;
        argument.required = true;
        argument.multiple = false;
        flag.argument = Some(argument);
        return Ok(UsagePart::Flag(flag));
    }

    Ok(UsagePart::Group(Group {
        mode: GroupMode::Sequence,
        required,
        multiple,
        parts,
    }))
}

const fn set_required(part: &mut UsagePart, required: bool) {
    match part {
        UsagePart::Argument(argument) => argument.required = required,
        UsagePart::Flag(flag) => flag.required = required,
        UsagePart::Group(group) => group.required = required,
    }
}

const fn set_multiple(part: &mut UsagePart, multiple: bool) {
    if !multiple {
        return;
    }
    match part {
        UsagePart::Argument(argument) => argument.multiple = true,
        UsagePart::Flag(flag) => flag.multiple = true,
        UsagePart::Group(group) => group.multiple = true,
    }
}

fn parse_command_names(
    input: &str,
    line_number: usize,
) -> Result<(Vec<String>, &str), InterpretError> {
    let input = input.trim_start();
    let Some(rest) = input.strip_prefix('{') else {
        return Err(InterpretError::new(
            line_number,
            "expected command names enclosed in `{}`",
        ));
    };

    let Some(end) = rest.find('}') else {
        return Err(InterpretError::new(
            line_number,
            "missing closing delimiter `}` for command names",
        ));
    };

    let names_part = &rest[..end];
    let mut names = Vec::new();
    for name in names_part.split('|') {
        let name = name.trim();
        if name.is_empty() {
            return Err(InterpretError::new(
                line_number,
                "a command name cannot be empty",
            ));
        }
        if name.chars().any(char::is_whitespace) {
            return Err(InterpretError::new(
                line_number,
                "a command name cannot contain whitespace",
            ));
        }
        names.push(name.to_string());
    }

    Ok((names, &rest[end + 1..]))
}

fn parse_flag_names(
    input: &str,
    line_number: usize,
) -> Result<(Option<String>, Option<String>), InterpretError> {
    let mut short = None;
    let mut long = None;

    for name in input.split(['|', ',']) {
        let name = name.trim();
        if name.is_empty() {
            continue;
        }

        let (target, name) = if let Some(name) = name.strip_prefix("--") {
            (&mut long, name)
        } else if let Some(name) = name.strip_prefix('-') {
            (&mut short, name)
        } else {
            return Err(InterpretError::new(
                line_number,
                format!("flag `{name}` must start with `-`"),
            ));
        };

        validate_flag_name(name, line_number)?;
        if target.is_some() {
            return Err(InterpretError::new(
                line_number,
                format!("flag `{name}` is declared more than once in the same entry"),
            ));
        }
        *target = Some(name.to_string());
    }

    if short.is_none() && long.is_none() {
        return Err(InterpretError::new(
            line_number,
            "a flag must have a short or long name",
        ));
    }

    Ok((short, long))
}

fn validate_flag_name(name: &str, line_number: usize) -> Result<(), InterpretError> {
    if name.is_empty() {
        return Err(InterpretError::new(
            line_number,
            "a flag name cannot be empty",
        ));
    }

    if !name
        .chars()
        .all(|ch| ch.is_alphanumeric() || matches!(ch, '-' | '_'))
    {
        return Err(InterpretError::new(
            line_number,
            format!("flag name `{name}` contains invalid characters"),
        ));
    }

    Ok(())
}

fn parse_argument_atom(
    input: &str,
    required: bool,
    line_number: usize,
) -> Result<Argument, InterpretError> {
    let (base, multiple) = strip_ellipsis(input.trim());
    if base.is_empty() {
        return Err(InterpretError::new(
            line_number,
            "an argument name cannot be empty",
        ));
    }

    let (name, values) = if let Some((name, values)) = base.split_once(':') {
        let mut parsed_values = Vec::new();
        for value in values.split('|') {
            let value = value.trim();
            if value.is_empty() {
                return Err(InterpretError::new(
                    line_number,
                    "an argument value cannot be empty",
                ));
            }
            parsed_values.push(value.to_string());
        }
        (name.trim(), parsed_values)
    } else {
        (base, Vec::new())
    };

    validate_argument_name(name, line_number)?;

    Ok(Argument {
        name: name.to_string(),
        values,
        required,
        multiple,
    })
}

fn validate_argument_name(name: &str, line_number: usize) -> Result<(), InterpretError> {
    if name.is_empty() {
        return Err(InterpretError::new(
            line_number,
            "an argument name cannot be empty",
        ));
    }

    if !name
        .chars()
        .all(|ch| ch.is_alphanumeric() || matches!(ch, '-' | '_'))
    {
        return Err(InterpretError::new(
            line_number,
            format!("argument name `{name}` contains invalid characters"),
        ));
    }

    Ok(())
}

fn is_single_argument(input: &str) -> bool {
    if input.starts_with('-') {
        return false;
    }
    if input.chars().any(char::is_whitespace) {
        return false;
    }
    if input
        .chars()
        .any(|ch| matches!(ch, '<' | '>' | '[' | ']' | '(' | ')' | '{' | '}'))
    {
        return false;
    }

    if let Some(pipe) = input.find('|') {
        return input.find(':').is_some_and(|colon| colon < pipe);
    }

    true
}

fn strip_ellipsis(input: &str) -> (&str, bool) {
    input
        .strip_suffix("...")
        .map_or((input, false), |base| (base.trim_end(), true))
}

fn split_description(
    line: &str,
    line_number: usize,
) -> Result<(&str, Option<String>), InterpretError> {
    let Some(index) = line.find('"') else {
        return Ok((line, None));
    };

    let (description, rest) = parse_quoted(&line[index..], line_number)?;
    if !rest.trim().is_empty() {
        return Err(InterpretError::new(
            line_number,
            "unexpected content after the quoted description",
        ));
    }

    Ok((&line[..index], Some(description)))
}

fn parse_quoted(input: &str, line_number: usize) -> Result<(String, &str), InterpretError> {
    let mut characters = input.char_indices();
    if characters.next().map(|(_, ch)| ch) != Some('"') {
        return Err(InterpretError::new(line_number, "expected a quoted string"));
    }

    let mut value = String::new();
    let mut escaped = false;

    for (offset, ch) in characters {
        if escaped {
            value.push(match ch {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => other,
            });
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Ok((value, &input[offset + ch.len_utf8()..]));
        } else {
            value.push(ch);
        }
    }

    Err(InterpretError::new(
        line_number,
        "unterminated quoted string",
    ))
}

fn tokenize(input: &str, line_number: usize) -> Result<Vec<String>, InterpretError> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut stack = Vec::new();

    for ch in input.chars() {
        if stack.is_empty() && ch.is_whitespace() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            continue;
        }

        if stack.is_empty() && ch == '|' {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            tokens.push(String::from("|"));
            continue;
        }

        current.push(ch);
        match ch {
            '<' => stack.push('>'),
            '[' => stack.push(']'),
            '(' => stack.push(')'),
            '{' => stack.push('}'),
            '>' | ']' | ')' | '}' => {
                let expected = stack.pop();
                if expected != Some(ch) {
                    return Err(InterpretError::new(
                        line_number,
                        format!("unmatched closing delimiter `{ch}`"),
                    ));
                }
            }
            _ => {}
        }
    }

    if !current.is_empty() {
        tokens.push(current);
    }

    if let Some(expected) = stack.last() {
        return Err(InterpretError::new(
            line_number,
            format!("missing closing delimiter `{expected}`"),
        ));
    }

    Ok(tokens)
}
