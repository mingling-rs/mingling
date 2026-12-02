use std::fmt::{self, Display, Formatter};

use super::ast::{Argument, Flag, GroupMode, Item, Section, Usage, UsageLang, UsagePart};

impl Display for UsageLang {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&render(self))
    }
}

fn render(lang: &UsageLang) -> String {
    let label_width = lang
        .sections
        .iter()
        .flat_map(|section| section.items.iter())
        .filter_map(item_label)
        .map(|label| label.chars().count())
        .max()
        .unwrap_or(0);

    let mut blocks = Vec::new();
    for (index, section) in lang.sections.iter().enumerate() {
        if index == 0 && section.title.is_none() {
            render_intro(section, label_width, &mut blocks);
        } else {
            let mut lines = Vec::new();
            if let Some(title) = &section.title {
                lines.push(format!("{}:", section_heading(title)));
            }
            append_items(&mut lines, &section.items, label_width, false);
            if !lines.is_empty() {
                blocks.push(lines.join("\n"));
            }
        }
    }

    blocks.join("\n\n").trim_end().to_string()
}

fn render_intro(section: &Section, label_width: usize, blocks: &mut Vec<String>) {
    let description = section.items.iter().find_map(|item| match item {
        Item::Usage(usage) => usage.description.as_deref(),
        _ => None,
    });
    if let Some(description) = description
        && !description.is_empty()
    {
        blocks.push(description.to_string());
    }

    let mut lines = Vec::new();
    append_items(&mut lines, &section.items, label_width, true);
    if !lines.is_empty() {
        blocks.push(lines.join("\n"));
    }
}

fn append_items(lines: &mut Vec<String>, items: &[Item], label_width: usize, intro: bool) {
    let mut usage_count = 0;

    for item in items {
        match item {
            Item::Usage(usage) => {
                let prefix = if intro && usage_count > 0 {
                    "       "
                } else {
                    "Usage: "
                };
                lines.push(format!("{prefix}{}", render_usage(usage)));
                usage_count += 1;
            }
            Item::Flag(entry) => lines.push(render_entry_line(
                &format_flag_label(&entry.flag),
                entry.description.as_deref(),
                label_width,
            )),
            Item::Subcommand(subcommand) => lines.push(render_entry_line(
                &subcommand.names.join(" | "),
                subcommand.description.as_deref(),
                label_width,
            )),
            Item::Text(text) => lines.push(text.clone()),
        }
    }
}

fn item_label(item: &Item) -> Option<String> {
    match item {
        Item::Flag(entry) => Some(format_flag_label(&entry.flag)),
        Item::Subcommand(subcommand) => Some(subcommand.names.join(" | ")),
        Item::Usage(_) | Item::Text(_) => None,
    }
}

fn render_entry_line(label: &str, description: Option<&str>, label_width: usize) -> String {
    let Some(description) = description else {
        return format!("  {label}");
    };
    if description.is_empty() {
        return format!("  {label}");
    }

    let padding = label_width.saturating_sub(label.chars().count()) + 4;
    format!("  {label}{}{description}", " ".repeat(padding))
}

fn render_usage(usage: &Usage) -> String {
    let mut rendered = usage.commands.join(" | ");
    if !usage.parts.is_empty() {
        if !rendered.is_empty() {
            rendered.push(' ');
        }
        rendered.push_str(
            &usage
                .parts
                .iter()
                .map(format_part)
                .collect::<Vec<_>>()
                .join(" "),
        );
    }
    rendered
}

fn format_part(part: &UsagePart) -> String {
    match part {
        UsagePart::Argument(argument) => format_argument(argument),
        UsagePart::Flag(flag) => {
            let label = format_flag_label(flag);
            if flag.required {
                label
            } else {
                format!("[{label}]")
            }
        }
        UsagePart::Group(group) => {
            let separator = if group.mode == GroupMode::Alternatives {
                " | "
            } else {
                " "
            };
            let mut content = group
                .parts
                .iter()
                .map(format_part)
                .collect::<Vec<_>>()
                .join(separator);
            if group.multiple {
                content.push_str(" ...");
            }
            if group.required {
                format!("<{content}>")
            } else {
                format!("[{content}]")
            }
        }
    }
}

fn format_argument(argument: &Argument) -> String {
    let body = argument_body(argument);
    if argument.required {
        format!("<{body}>")
    } else {
        format!("[{body}]")
    }
}

fn argument_body(argument: &Argument) -> String {
    let mut body = argument.name.to_uppercase();
    if !argument.values.is_empty() {
        body.push(':');
        body.push_str(&argument.values.join("|"));
    }
    if argument.multiple {
        body.push_str(" ...");
    }
    body
}

fn format_flag_label(flag: &Flag) -> String {
    let mut names = Vec::new();
    if let Some(short) = &flag.short {
        names.push(format!("-{short}"));
    }
    if let Some(long) = &flag.long {
        names.push(format!("--{long}"));
    }

    let mut label = names.join(", ");
    if let Some(argument) = &flag.argument {
        if !label.is_empty() {
            label.push(' ');
        }
        label.push_str(&format_argument(argument));
    }
    if flag.multiple {
        label.push_str(" ...");
    }
    label
}

fn section_heading(title: &str) -> String {
    if title.chars().any(|ch| ch.is_ascii_lowercase()) {
        return title.to_string();
    }

    let mut characters = title.chars();
    let Some(first) = characters.next() else {
        return String::new();
    };

    let mut heading = String::new();
    heading.extend(first.to_uppercase());
    heading.push_str(&characters.as_str().to_lowercase());
    heading
}
