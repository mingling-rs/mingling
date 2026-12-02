use super::*;

const README_INPUT: &str = r#"{task} <subcommand> <title> [labels...] [--verbose|--quiet] "Manage tasks"

:FLAGS
(-v|--verbose) "Show detailed output"
(-q|--quiet) "Suppress non-error output"

:SUBCOMMANDS
{add|create} "Create a task"
{list} "List tasks"
{remove} "Delete a task"

:
"Run `task --help` for more information""#;

const README_OUTPUT: &str = r"Manage tasks

Usage: task <SUBCOMMAND> <TITLE> [LABELS ...] [--verbose | --quiet]

Flags:
  -v, --verbose    Show detailed output
  -q, --quiet      Suppress non-error output

Subcommands:
  add | create     Create a task
  list             List tasks
  remove           Delete a task

Run `task --help` for more information";

const ALL_FORMS_INPUT: &str = r#"{cmd} <required> [optional] <required...> [optional...] --flag -F -f -f,--flag [-f <required>] <-F <required>> [-f <required>...] <-F <required>...> [-f,--flag <required>...] <fruits:apple|banana|orange> [fruits:apple|banana|orange] "All forms""#;

const ALL_FORMS_OUTPUT: &str = "All forms\n\nUsage: cmd <REQUIRED> [OPTIONAL] <REQUIRED ...> [OPTIONAL ...] --flag -F -f -f, --flag [-f <REQUIRED>] -F <REQUIRED> [-f <REQUIRED> ...] -F <REQUIRED> ... [-f, --flag <REQUIRED> ...] <FRUITS:apple|banana|orange> [FRUITS:apple|banana|orange]";

fn parse(input: &str) -> UsageLang {
    // UNWRAP: the test inputs are expected to parse successfully.
    input.parse().unwrap()
}

fn parse_error(input: &str) -> InterpretError {
    // UNWRAP: the test inputs are expected to fail parsing.
    input.parse::<UsageLang>().unwrap_err()
}

fn expect_argument(part: &UsagePart) -> &Argument {
    match part {
        UsagePart::Argument(argument) => argument,
        // PANIC: test helper; reaching this branch means the parsed shape is wrong.
        other => panic!("expected an argument, got {other:?}"),
    }
}

fn expect_flag(part: &UsagePart) -> &Flag {
    match part {
        UsagePart::Flag(flag) => flag,
        // PANIC: test helper; reaching this branch means the parsed shape is wrong.
        other => panic!("expected a flag, got {other:?}"),
    }
}

#[test]
fn readme_example_renders_as_documented() {
    assert_eq!(parse(README_INPUT).to_string(), README_OUTPUT);
}

#[test]
fn readme_example_has_expected_ast() {
    let usage_lang = parse(README_INPUT);
    assert_eq!(usage_lang.sections.len(), 4);

    let intro = &usage_lang.sections[0];
    assert_eq!(intro.title, None);
    let [Item::Usage(usage)] = intro.items.as_slice() else {
        // PANIC: the fixture contains exactly one usage line in the intro.
        panic!("expected exactly one usage item");
    };
    assert_eq!(usage.commands, ["task"]);
    assert_eq!(usage.description.as_deref(), Some("Manage tasks"));
    assert_eq!(usage.parts.len(), 4);

    let subcommand = expect_argument(&usage.parts[0]);
    assert_eq!(subcommand.name, "subcommand");
    assert!(subcommand.required);
    assert!(!subcommand.multiple);
    assert!(subcommand.values.is_empty());

    let title = expect_argument(&usage.parts[1]);
    assert_eq!(title.name, "title");
    assert!(title.required);

    let labels = expect_argument(&usage.parts[2]);
    assert_eq!(labels.name, "labels");
    assert!(!labels.required);
    assert!(labels.multiple);

    let UsagePart::Group(alternatives) = &usage.parts[3] else {
        // PANIC: `[--verbose|--quiet]` parses as an alternatives group.
        panic!("expected an alternatives group");
    };
    assert_eq!(alternatives.mode, GroupMode::Alternatives);
    assert!(!alternatives.required);
    assert!(!alternatives.multiple);
    assert_eq!(alternatives.parts.len(), 2);

    let verbose = expect_flag(&alternatives.parts[0]);
    assert_eq!(verbose.short, None);
    assert_eq!(verbose.long.as_deref(), Some("verbose"));
    assert!(verbose.required);

    let quiet = expect_flag(&alternatives.parts[1]);
    assert_eq!(quiet.short, None);
    assert_eq!(quiet.long.as_deref(), Some("quiet"));

    let flags = &usage_lang.sections[1];
    assert_eq!(flags.title.as_deref(), Some("FLAGS"));
    assert_eq!(flags.items.len(), 2);
    let Item::Flag(verbose_entry) = &flags.items[0] else {
        // PANIC: the flags section only contains flag entries.
        panic!("expected a flag entry");
    };
    assert_eq!(verbose_entry.flag.short.as_deref(), Some("v"));
    assert_eq!(verbose_entry.flag.long.as_deref(), Some("verbose"));
    assert_eq!(
        verbose_entry.description.as_deref(),
        Some("Show detailed output")
    );

    let subcommands = &usage_lang.sections[2];
    assert_eq!(subcommands.title.as_deref(), Some("SUBCOMMANDS"));
    assert_eq!(subcommands.items.len(), 3);
    let Item::Subcommand(add) = &subcommands.items[0] else {
        // PANIC: the subcommands section only contains subcommand entries.
        panic!("expected a subcommand entry");
    };
    assert_eq!(add.names, ["add", "create"]);
    assert_eq!(add.description.as_deref(), Some("Create a task"));

    let annotation = &usage_lang.sections[3];
    assert_eq!(annotation.title, None);
    assert_eq!(
        annotation.items,
        [Item::Text(
            "Run `task --help` for more information".to_string()
        )]
    );
}

#[test]
fn parses_every_documented_shape() {
    let usage_lang = parse(ALL_FORMS_INPUT);
    let Item::Usage(usage) = &usage_lang.sections[0].items[0] else {
        // PANIC: the fixture starts with a usage line.
        panic!("expected a usage item");
    };
    assert_eq!(usage.parts.len(), 15);

    let required = expect_argument(&usage.parts[0]);
    assert_eq!(required.name, "required");
    assert!(required.required);
    assert!(!required.multiple);

    let optional = expect_argument(&usage.parts[1]);
    assert_eq!(optional.name, "optional");
    assert!(!optional.required);
    assert!(!optional.multiple);

    let required_multiple = expect_argument(&usage.parts[2]);
    assert_eq!(required_multiple.name, "required");
    assert!(required_multiple.required);
    assert!(required_multiple.multiple);

    let optional_multiple = expect_argument(&usage.parts[3]);
    assert_eq!(optional_multiple.name, "optional");
    assert!(!optional_multiple.required);
    assert!(optional_multiple.multiple);

    let long_flag = expect_flag(&usage.parts[4]);
    assert_eq!(long_flag.long.as_deref(), Some("flag"));
    assert_eq!(long_flag.short, None);
    assert!(long_flag.required);

    let upper_short = expect_flag(&usage.parts[5]);
    assert_eq!(upper_short.short.as_deref(), Some("F"));

    let lower_short = expect_flag(&usage.parts[6]);
    assert_eq!(lower_short.short.as_deref(), Some("f"));

    let alias = expect_flag(&usage.parts[7]);
    assert_eq!(alias.short.as_deref(), Some("f"));
    assert_eq!(alias.long.as_deref(), Some("flag"));

    let optional_value = expect_flag(&usage.parts[8]);
    assert!(!optional_value.required);
    assert!(!optional_value.multiple);
    // UNWRAP: the fixture declares a value for this flag.
    let value = optional_value.argument.as_ref().expect("argument");
    assert_eq!(value.name, "required");
    assert!(value.required);
    assert!(!value.multiple);

    let required_value = expect_flag(&usage.parts[9]);
    assert!(required_value.required);
    assert!(required_value.argument.is_some());

    let repeated_optional = expect_flag(&usage.parts[10]);
    assert!(!repeated_optional.required);
    assert!(repeated_optional.multiple);
    assert!(repeated_optional.argument.is_some());

    let repeated_required = expect_flag(&usage.parts[11]);
    assert!(repeated_required.required);
    assert!(repeated_required.multiple);

    let repeated_alias = expect_flag(&usage.parts[12]);
    assert_eq!(repeated_alias.short.as_deref(), Some("f"));
    assert_eq!(repeated_alias.long.as_deref(), Some("flag"));
    assert!(!repeated_alias.required);
    assert!(repeated_alias.multiple);

    let enum_required = expect_argument(&usage.parts[13]);
    assert_eq!(enum_required.name, "fruits");
    assert_eq!(enum_required.values, ["apple", "banana", "orange"]);
    assert!(enum_required.required);

    let enum_optional = expect_argument(&usage.parts[14]);
    assert_eq!(enum_optional.name, "fruits");
    assert_eq!(enum_optional.values, ["apple", "banana", "orange"]);
    assert!(!enum_optional.required);

    assert_eq!(usage.description.as_deref(), Some("All forms"));
}

#[test]
fn renders_every_documented_shape() {
    assert_eq!(parse(ALL_FORMS_INPUT).to_string(), ALL_FORMS_OUTPUT);
}

#[test]
fn parses_flag_entries_with_arguments() {
    let usage_lang = parse(
        r#":FLAGS
(-f,--file <path>...) "file to read"
(-v | --verbose) "verbose""#,
    );

    let flags = &usage_lang.sections[0];
    assert_eq!(flags.title.as_deref(), Some("FLAGS"));

    let Item::Flag(file) = &flags.items[0] else {
        // PANIC: the flags section only contains flag entries.
        panic!("expected a flag entry");
    };
    assert_eq!(file.flag.short.as_deref(), Some("f"));
    assert_eq!(file.flag.long.as_deref(), Some("file"));
    assert!(file.flag.multiple);
    assert!(!file.flag.required);
    // UNWRAP: the fixture declares a value for this flag.
    let path = file.flag.argument.as_ref().expect("argument");
    assert_eq!(path.name, "path");
    assert!(path.required);

    let Item::Flag(verbose) = &flags.items[1] else {
        // PANIC: the flags section only contains flag entries.
        panic!("expected a flag entry");
    };
    assert_eq!(verbose.flag.short.as_deref(), Some("v"));
    assert_eq!(verbose.flag.long.as_deref(), Some("verbose"));
    assert!(!verbose.flag.multiple);
}

#[test]
fn aligns_descriptions_across_all_entry_sections() {
    let rendered = parse(
        r#":FLAGS
(-f,--file <path>...) "file to read"
(-v | --verbose) "show details""#,
    )
    .to_string();

    let lines: Vec<&str> = rendered.lines().collect();
    assert_eq!(lines[0], "Flags:");
    assert!(lines[1].starts_with("  -f, --file <PATH> ..."));
    assert_eq!(
        lines[1].find("file to read"),
        lines[2].find("show details"),
        "descriptions should share a column"
    );
}

#[test]
fn renders_multiple_usage_lines_with_continuation_indent() {
    let rendered = parse(
        r#"{add|create} <title> "Create a task"
{add|create} <title> --verbose "Create a task verbosely""#,
    )
    .to_string();

    assert_eq!(
        rendered,
        "Create a task\n\nUsage: add | create <TITLE>\n       add | create <TITLE> --verbose"
    );
}

#[test]
fn parses_escapes_in_quoted_strings() {
    let usage_lang = parse(r#"{cmd} <x> "line\nnext \"quoted\" and \\ backslash""#);
    let Item::Usage(usage) = &usage_lang.sections[0].items[0] else {
        // PANIC: the fixture starts with a usage line.
        panic!("expected a usage item");
    };

    assert_eq!(
        usage.description.as_deref(),
        Some("line\nnext \"quoted\" and \\ backslash")
    );
}

#[test]
fn skips_comments_and_blank_lines() {
    let usage_lang = parse(
        r#"# leading comment

{cmd} <x>

# flag comment
:FLAGS
(--flag) "a flag""#,
    );

    assert_eq!(usage_lang.sections.len(), 2);
    assert_eq!(usage_lang.sections[0].title, None);
    assert_eq!(usage_lang.sections[1].title.as_deref(), Some("FLAGS"));
}

#[test]
fn accepts_crlf_input() {
    let rendered = parse("{cmd} <x>\r\n\r\n:FLAGS\r\n(--flag) \"x\"\r\n").to_string();
    assert_eq!(rendered, "Usage: cmd <X>\n\nFlags:\n  --flag    x");
}

#[test]
fn empty_input_renders_as_empty_string() {
    assert_eq!(parse("").to_string(), "");
    assert_eq!(parse("   \n# only a comment\n\n").to_string(), "");
    assert!(parse("").sections.is_empty());
}

#[test]
fn rejects_unterminated_groups() {
    let error = parse_error("{cmd} <unclosed");
    assert_eq!(error.line, 1);
    assert!(error.message.contains("missing closing delimiter"));
}

#[test]
fn rejects_mismatched_delimiters() {
    let error = parse_error("{cmd} [arg>");
    assert_eq!(error.line, 1);
    assert!(error.message.contains("unmatched closing delimiter `>`"));
}

#[test]
fn rejects_empty_alternatives() {
    let error = parse_error("{cmd} [--a|]");
    assert!(error.message.contains("alternative cannot be empty"));
}

#[test]
fn rejects_unterminated_descriptions() {
    let error = parse_error(r#"{cmd} <x> "unterminated"#);
    assert!(error.message.contains("unterminated quoted string"));
}

#[test]
fn rejects_content_after_text() {
    let error = parse_error(r#""text" "more""#);
    assert!(
        error
            .message
            .contains("unexpected content after the quoted text")
    );
}

#[test]
fn rejects_bare_arguments_at_top_level() {
    let error = parse_error("{cmd} bare");
    assert!(error.message.contains("expected an argument or flag"));
}

#[test]
fn rejects_invalid_flags() {
    let error = parse_error(":FLAGS\n(-)");
    assert_eq!(error.line, 2);
    assert!(error.message.contains("flag name cannot be empty"));
}

#[test]
fn rejects_flags_without_parentheses_in_flags_section() {
    let error = parse_error(":FLAGS\n--flag \"desc\"");
    assert_eq!(error.line, 2);
    assert!(error.message.contains("enclosed in parentheses"));
}

#[test]
fn rejects_duplicate_flag_names_in_one_entry() {
    let error = parse_error(":FLAGS\n(-f,--file,-x) \"desc\"");
    assert!(error.message.contains("declared more than once"));
}

#[test]
fn reports_the_line_where_the_error_occurs() {
    let error = parse_error("{cmd} <x>\n\n:FLAGS\n--flag");
    assert_eq!(error.line, 4);
    assert!(error.to_string().starts_with("line 4: "));
}

#[test]
fn constructs_from_supported_source_types() {
    let text = "{cmd} <x>";

    // UNWRAP: the input is valid; a failure here indicates a regression.
    let from_str = UsageLang::try_from(text).unwrap();
    // UNWRAP: the input is valid; a failure here indicates a regression.
    let from_string = UsageLang::try_from(text.to_string()).unwrap();
    // UNWRAP: the input is valid; a failure here indicates a regression.
    let from_ref_string = UsageLang::try_from(&text.to_string()).unwrap();
    // UNWRAP: the input is valid; a failure here indicates a regression.
    let from_parse = text.parse::<UsageLang>().unwrap();

    assert_eq!(from_str, from_string);
    assert_eq!(from_str, from_ref_string);
    assert_eq!(from_str, from_parse);
}
