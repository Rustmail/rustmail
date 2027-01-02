use crate::prelude::commands::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;

pub const MAX_SNIPPET_LENGTH: usize = 4000;

const SUBCOMMANDS: &[&str] = &["create", "list", "show", "edit", "delete"];

static KEY: Argument = Argument::in_words("key", Text::SnippetKey, Text::ExampleKeyword);
static KEY_OR_SUBCOMMAND: Argument = Argument::in_words(
    "key",
    Text::SnippetKeyOrOneOf {
        choices: SUBCOMMANDS,
    },
    Text::ExampleKeyword,
);
static CONTENT: Argument = Argument::in_words(
    "content",
    Text::SnippetContent {
        max: MAX_SNIPPET_LENGTH as u64,
    },
    Text::ExampleReply,
);

pub static SNIPPET_CREATE: Usage =
    Usage::new("snippet create", &[Required(&KEY), Required(&CONTENT)]);
pub static SNIPPET_LIST: Usage = Usage::new("snippet list", &[]);
pub static SNIPPET_SHOW: Usage = Usage::new("snippet show", &[Required(&KEY)]);
pub static SNIPPET_EDIT: Usage = Usage::new("snippet edit", &[Required(&KEY), Required(&CONTENT)]);
pub static SNIPPET_DELETE: Usage = Usage::new("snippet delete", &[Required(&KEY)]);
pub static SNIPPET_USE_ON_SLASH: Usage =
    Usage::new("snippet use", &[Required(&KEY)]).only_on(Surfaces::SlashOnly);
pub static SNIPPET_USE_ON_TEXT: Usage =
    Usage::new("snippet", &[Required(&KEY)]).only_on(Surfaces::TextOnly);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnippetArgs {
    Create { key: String, content: String },
    List,
    Show { key: String },
    Edit { key: String, content: String },
    Delete { key: String },
    Use { key: String },
}

pub fn parse_snippet_text(args: &str) -> ModmailResult<SnippetArgs> {
    let (action, rest) = args.split_once(char::is_whitespace).unwrap_or((args, ""));
    let rest = rest.trim();
    let (key, content) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));

    match action {
        "" => Err(SNIPPET_USE_ON_TEXT.missing(&KEY_OR_SUBCOMMAND)),
        "list" => Ok(SnippetArgs::List),
        "create" => new_snippet(key, content),
        "edit" => edited_snippet(key, content),
        "show" => Ok(SnippetArgs::Show {
            key: SNIPPET_SHOW.given(rest, &KEY)?,
        }),
        "delete" => Ok(SnippetArgs::Delete {
            key: SNIPPET_DELETE.given(rest, &KEY)?,
        }),
        key => Ok(SnippetArgs::Use {
            key: key.to_string(),
        }),
    }
}

pub fn parse_snippet_slash(options: &SlashOptions) -> ModmailResult<SnippetArgs> {
    let key = options.string("key").unwrap_or_default();
    let content = options.string("content").unwrap_or_default();

    match options.subcommand().as_slice() {
        ["create"] => new_snippet(key, content),
        ["list"] => Ok(SnippetArgs::List),
        ["show"] => Ok(SnippetArgs::Show {
            key: SNIPPET_SHOW.given(key, &KEY)?,
        }),
        ["edit"] => edited_snippet(key, content),
        ["delete"] => Ok(SnippetArgs::Delete {
            key: SNIPPET_DELETE.given(key, &KEY)?,
        }),
        ["use"] => Ok(SnippetArgs::Use {
            key: SNIPPET_USE_ON_SLASH.given(key, &KEY)?,
        }),
        _ => Err(unreadable_command()),
    }
}

fn new_snippet(key: &str, content: &str) -> ModmailResult<SnippetArgs> {
    let key = SNIPPET_CREATE.given(key, &KEY)?;
    let is_valid = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    if !key.chars().all(is_valid) {
        return Err(SNIPPET_CREATE.wrong(&KEY, Text::NotASnippetKey { typed: key }));
    }
    Ok(SnippetArgs::Create {
        key,
        content: short_enough(content, &SNIPPET_CREATE)?,
    })
}

fn edited_snippet(key: &str, content: &str) -> ModmailResult<SnippetArgs> {
    Ok(SnippetArgs::Edit {
        key: SNIPPET_EDIT.given(key, &KEY)?,
        content: short_enough(content, &SNIPPET_EDIT)?,
    })
}

fn short_enough(content: &str, usage: &'static Usage) -> ModmailResult<String> {
    let content = usage.given(content, &CONTENT)?;
    if content.chars().count() > MAX_SNIPPET_LENGTH {
        return Err(usage.wrong(&CONTENT, Text::SnippetContentTooLong));
    }
    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::*;

    #[test]
    fn text_actions() {
        assert_eq!(
            parse_snippet_text("create greet Hello  there").unwrap(),
            SnippetArgs::Create {
                key: "greet".into(),
                content: "Hello  there".into(),
            }
        );
        assert_eq!(parse_snippet_text("list").unwrap(), SnippetArgs::List);
        assert_eq!(
            parse_snippet_text("delete greet").unwrap(),
            SnippetArgs::Delete {
                key: "greet".into()
            }
        );
        assert_eq!(
            parse_snippet_text("greet").unwrap(),
            SnippetArgs::Use {
                key: "greet".into()
            }
        );
    }

    #[test]
    fn text_names_the_missing_argument() {
        for (typed, problem) in [
            ("", "The argument `key` is missing."),
            ("create", "The argument `key` is missing."),
            ("create greet", "The argument `content` is missing."),
            ("edit greet", "The argument `content` is missing."),
            ("show", "The argument `key` is missing."),
            ("delete", "The argument `key` is missing."),
        ] {
            assert_eq!(told(parse_snippet_text(typed)), problem);
        }
    }

    #[test]
    fn a_snippet_command_with_nothing_else_lists_its_subcommands() {
        let expected = usage_error(parse_snippet_text("")).expected;

        assert_eq!(
            expected.in_language(Language::English),
            "the key of a snippet, or `create`, `list`, `show`, `edit` or `delete`"
        );
    }

    #[test]
    fn create_validates_key_and_length() {
        assert_eq!(
            told(parse_snippet_text("create bad!key hi")),
            "`bad!key` cannot be the key of a snippet."
        );
        let long = format!("create k {}", "x".repeat(MAX_SNIPPET_LENGTH + 1));
        assert_eq!(told(parse_snippet_text(&long)), "The content is too long.");
    }

    #[test]
    fn the_length_of_a_snippet_is_counted_in_characters() {
        let accented = "é".repeat(MAX_SNIPPET_LENGTH);

        assert!(parse_snippet_text(&format!("edit k {accented}")).is_ok());
        assert!(parse_snippet_text(&format!("edit k {accented}é")).is_err());
    }

    #[test]
    fn slash_subcommands() {
        let create = SlashOptions::default()
            .with_subcommand(&["create"])
            .with("key", OptionValue::String("greet".into()))
            .with("content", OptionValue::String("Hello".into()));
        assert_eq!(
            parse_snippet_slash(&create).unwrap(),
            SnippetArgs::Create {
                key: "greet".into(),
                content: "Hello".into(),
            }
        );

        let list = SlashOptions::default().with_subcommand(&["list"]);
        assert_eq!(parse_snippet_slash(&list).unwrap(), SnippetArgs::List);

        assert!(parse_snippet_slash(&SlashOptions::default()).is_err());
    }
}
